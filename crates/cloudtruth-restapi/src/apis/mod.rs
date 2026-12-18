use reqwest::{Method, Url};
use std::error;
use std::fmt;

#[derive(Debug, Clone)]
pub struct ResponseContent<T> {
    pub status: reqwest::StatusCode,
    pub content: String,
    pub entity: Option<T>,
}

#[derive(Debug)]
pub enum Error<T> {
    Reqwest(reqwest::Error),
    Serde(serde_json::Error),
    Io(std::io::Error),
    ResponseError(ResponseContent<T>),
}

impl<T> fmt::Display for Error<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (module, e) = match self {
            Error::Reqwest(e) => ("reqwest", error_with_causes(e)),
            Error::Serde(e) => ("serde", serde_error_without_value(e)),
            Error::Io(e) => ("IO", e.to_string()),
            Error::ResponseError(e) => ("response", format!("status code {}", e.status)),
        };
        write!(f, "error in {}: {}", module, e)
    }
}

impl<T: fmt::Debug> error::Error for Error<T> {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        Some(match self {
            Error::Reqwest(e) => e,
            Error::Serde(e) => e,
            Error::Io(e) => e,
            Error::ResponseError(_) => return None,
        })
    }
}

impl<T> From<reqwest::Error> for Error<T> {
    fn from(e: reqwest::Error) -> Self {
        Error::Reqwest(e)
    }
}

impl<T> From<serde_json::Error> for Error<T> {
    fn from(e: serde_json::Error) -> Self {
        Error::Serde(e)
    }
}

impl<T> From<std::io::Error> for Error<T> {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

pub fn urlencode<T: AsRef<str>>(s: T) -> String {
    ::url::form_urlencoded::byte_serialize(s.as_ref().as_bytes()).collect()
}

pub mod api_api;
pub mod audit_api;
pub mod backup_api;
pub mod environments_api;
pub mod features_api;
pub mod grants_api;
pub mod groups_api;
pub mod import_api;
pub mod integrations_api;
pub mod invitations_api;
pub mod memberships_api;
pub mod organizations_api;
pub mod projects_api;
pub mod serviceaccounts_api;
pub mod types_api;
pub mod users_api;
pub mod utils_api;

pub mod configuration;

/// The text of a value can be secret, so this leaves it out of the message.
fn serde_error_without_value(err: &serde_json::Error) -> String {
    let message = err.to_string();
    match (message.find(": string \""), message.rfind("\", expected")) {
        (Some(start), Some(end)) if start < end => {
            format!("{}: string{}", &message[..start], &message[end + 1..])
        }
        _ => message,
    }
}

pub fn handle_serde_error<T>(
    err: serde_json::Error,
    method: &Method,
    url: &Url,
    content: &str,
    rest_debug: bool,
) -> Error<T> {
    if err.is_data() {
        // the response can contain secret values, so it is only shown when debugging
        if rest_debug {
            eprintln!("{} {} error content:\n{}\n", method, url, content);
        } else {
            eprintln!(
                "{} {}: could not read the response (set CLOUDTRUTH_REST_DEBUG=true to show it)\n",
                method, url
            );
        }
        if err.line() == 1 {
            // the column counts bytes, so make sure it's at the start of a character
            let mut column = err.column().min(content.len());
            while !content.is_char_boundary(column) {
                column -= 1;
            }
            let (before, after) = content.split_at(column);
            let start = before
                .rfind('{')
                .or_else(|| before.char_indices().rev().nth(99).map(|(index, _)| index))
                .unwrap_or(0);
            // TODO: ignore values containing '}'??
            let end = after
                .find('}')
                .map_or(content.len(), |index| column + index + 1);
            let shortened = &content[start..end];

            let mut fieldname = "Unknown";
            if let Some(end) = before.rfind("\":") {
                if let Some(start) = before[..end].rfind('\"') {
                    fieldname = &before[start + 1..end];
                }
            }

            if rest_debug {
                eprintln!("Context (circa {}):\n  {}\n", column, shortened);
            }
            eprintln!("Likely field: {}\n", fieldname);
        }
    }
    Error::Serde(err)
}

macro_rules! function {
    () => {{
        fn f() {}
        fn type_name_of<T>(_: T) -> &'static str {
            std::any::type_name::<T>()
        }
        let name = type_name_of(f);

        // Find and cut the rest of the path
        match &name[..name.len() - 3].rfind(':') {
            Some(pos) => &name[pos + 1..name.len() - 3],
            None => &name[..name.len() - 3],
        }
    }};
}

pub(crate) use function;

/// The message from reqwest leaves out what went wrong, so this adds each underlying error to it.
fn error_with_causes(err: &dyn error::Error) -> String {
    let mut message = err.to_string();
    let mut source = err.source();
    while let Some(cause) = source {
        message.push_str(&format!(": {}", cause));
        source = cause.source();
    }
    message
}
