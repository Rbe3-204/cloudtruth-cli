use color_eyre::eyre::{Result, WrapErr};
use color_eyre::Report;
use jiff::civil::{Date, DateTime, Time};
use jiff::fmt::rfc2822::DateTimeParser;
use jiff::{tz::Offset, Timestamp};
use std::collections::HashMap;
use std::error;
use std::fmt;
use std::fmt::Formatter;
use std::io::{stdin, stdout, IsTerminal, Write};
use std::str;
use termcolor::{Color, ColorChoice, ColorSpec, StandardStream, WriteColor};

// The `DEL_CONFIRM` is the default value for delete confirmation across different types
pub const DEL_CONFIRM: Option<bool> = Some(false);
pub const REDACTED: &str = "*****";
// old format but server is not accepting it now
// pub const ISO8601: &str = "%Y-%m-%dT%H:%M:%S%.fZ";
pub const ISO8601: &str = "%Y-%m-%dT%H:%M:%S%.6fZ";
pub const SEPARATOR: &str = "=========================";
pub const API_KEY_PAGE: &str = "\"API Access\"";

#[derive(Clone, Debug)]
pub enum ApplicationError {
    InvalidApiUrl(String),
}

impl fmt::Display for ApplicationError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            ApplicationError::InvalidApiUrl(api_url) => {
                write!(f, "No equivalent application URL for API: {api_url}")
            }
        }
    }
}

impl error::Error for ApplicationError {}

/// Print a message to stderr in the specified color.
pub fn stderr_message(message: String, color: Color) {
    let mut stderr = StandardStream::stderr(ColorChoice::Auto);
    let mut color_spec = ColorSpec::new();
    color_spec.set_fg(Some(color));

    stderr.set_color(&color_spec).unwrap_or_default();
    writeln!(&mut stderr, "{message}").unwrap_or_default();
    stderr.reset().unwrap_or_default();
}

/// Print the provided message to stderr in 'Yellow'.
pub fn warning_message<S: Into<String>>(message: S) {
    stderr_message(message.into(), Color::Yellow);
}

/// Print the provided message to stderr in 'Red'.
pub fn error_message<S: Into<String>>(message: S) {
    stderr_message(message.into(), Color::Red);
}

/// Print the provided message to stderr in 'Cyan'.
pub fn help_message<S: Into<String>>(message: S) {
    stderr_message(message.into(), Color::Cyan);
}

pub fn error_no_environment_message(env_name: &str) {
    error_message(format!(
        "The '{env_name}' environment could not be found in your account.",
    ));
}

/// Add "WARN:" prefix to the message, and print it to stderr
pub fn warn_user<S: Into<String>>(message: S) {
    warning_message(format!("WARN: {}", message.into()));
}

/// Simple method for standardizing the message when no sub-command is executed.
/// Reads a value without showing it as it is typed. When the input isn't a terminal,
/// such as a pipe, this reads one line from it.
pub fn read_hidden_value() -> std::io::Result<String> {
    if stdin().is_terminal() {
        return rpassword::read_password();
    }
    let mut value = String::new();
    stdin().read_line(&mut value)?;
    remove_line_ending(&mut value);
    Ok(value)
}

fn remove_line_ending(value: &mut String) {
    if value.ends_with('\n') {
        value.pop();
        if value.ends_with('\r') {
            value.pop();
        }
    }
}

/// Reads a file the user named, with an error that says which file couldn't be read.
pub fn read_file(filename: &str) -> Result<String> {
    std::fs::read_to_string(filename)
        .wrap_err_with(|| format!("Failed to read the file '{filename}'"))
}

pub fn warn_missing_subcommand(command: &str) {
    warn_user(format!("No '{command}' sub-command executed."));
}

/// Method for standardizing message about list of warnings.
pub fn warn_unresolved_params(errors: &[String]) {
    if !errors.is_empty() {
        warning_message(format!(
            "Errors resolving parameters:\n{}\n",
            errors.join("\n")
        ));
    }
}

/// Format the strings in the list of errors
pub fn format_param_error(param_name: &str, param_err: &str) -> String {
    format!("   {param_name}: {param_err}")
}

/// Prompts the user for 'y/n' output.
///
/// If the user answers 'y' (case insensitive), 'true' is returned.
/// If the user answers 'n' (case insensitive), 'false' is returned.
/// The prompt will be repeated upto 3 times if the users does not enter 'y|n'. If the
/// max tries are exceeded, it returns 'false'.
pub fn user_confirm(message: String, default: Option<bool>) -> bool {
    let max_tries = 3;
    let mut confirmed = false;
    let action = match default {
        None => "y/n",
        Some(true) => "Y/n",
        Some(false) => "y/N",
    };

    for _ in 0..max_tries {
        let mut input = String::new();
        print!("{message}? ({action}) ");
        stdout().flush().unwrap();
        let _ = stdin().read_line(&mut input);
        input = input.trim().to_string().to_lowercase();
        if input.is_empty() {
            if let Some(value) = default {
                confirmed = value;
                break;
            }
        }
        if input.as_str() == "y" || input.as_str() == "yes" {
            confirmed = true;
            break;
        }
        if input.as_str() == "n" || input.as_str() == "no" {
            break;
        }
    }
    confirmed
}

/// Get the web application URL for the `API_KEY_PAGE`
pub fn get_api_access_url(api_url: &str) -> Result<String> {
    // remove the any trailing '/'
    let mut api = api_url.to_string();
    if api.ends_with('/') {
        api.truncate(api.len() - 1);
    }
    let api_access_path = "organization/api";
    if api.starts_with("https://localhost:8000") {
        return Ok(format!("https://localhost:7000/{api_access_path}"));
    }
    if api.starts_with("https://api.") && api.ends_with("cloudtruth.io") {
        return Ok(format!(
            "{}/{}",
            api.replace("https://api", "https://app"),
            api_access_path
        ));
    }
    Err(Report::new(ApplicationError::InvalidApiUrl(
        api_url.to_string(),
    )))
}

/// Quick pass at providing a current-time in an acceptable time format for the server.
pub fn current_time() -> String {
    Timestamp::now().strftime(ISO8601).to_string()
}

/// The current date in UTC
pub fn today() -> Date {
    Offset::UTC.to_datetime(Timestamp::now()).date()
}

/// Parse a list of key=value pairs separated by commas (example: foo=bar,bar=qux) into a HashMap
pub fn parse_key_value_pairs(input: &str) -> Option<HashMap<String, String>> {
    input
        .split(',')
        .map(|pair| {
            pair.split_once('=')
                .map(|(key, value)| (key.to_string(), value.to_string()))
        })
        .collect()
}

/// Takes an optional CLI argument (`Option<&str>`) attempts to parse it to a valid `DateTime`, and
/// returns the ISO format that the API expects.
///
/// If this is not a recognized date-time format, it will return `None`.
pub fn parse_datetime(input: Option<&str>) -> Option<String> {
    let input = input?;
    let timestamp = |t: Timestamp| t.strftime(ISO8601).to_string();
    let utc = |d: DateTime| d.strftime(ISO8601).to_string();

    if let Ok(rfc2822) = DateTimeParser::new().parse_timestamp(input) {
        Some(timestamp(rfc2822))
    } else if let Ok(rfc3339) = Timestamp::strptime("%Y-%m-%dT%H:%M:%S%.f%:z", input) {
        Some(timestamp(rfc3339))
    } else if let Ok(datetime) = DateTime::strptime("%Y-%m-%dT%H:%M:%S%.fZ", input) {
        Some(utc(datetime))
    } else if let Ok(datetime) = DateTime::strptime("%Y-%m-%dT%H:%M:%S%.f", input) {
        Some(utc(datetime))
    } else if let Ok(time_only) = Time::strptime("%H:%M:%S%.f", input) {
        Some(utc(today().to_datetime(time_only)))
    } else {
        ["%Y-%m-%d", "%m-%d-%Y", "%m/%d/%Y"]
            .iter()
            .find_map(|format| Date::strptime(format, input).ok())
            .map(|date| utc(date.to_datetime(Time::midnight())))
    }
}

/// Returns a tag value, if the input value is not a recognized date-time format.
pub fn parse_tag(input: Option<&str>) -> Option<String> {
    if parse_datetime(input).is_some() {
        None
    } else {
        input.map(String::from)
    }
}

/// Return the default value of a type according to the `Default` trait.
///
/// The type to return is inferred from context; this is equivalent to
/// `Default::default()` but shorter to type.
///
/// See: https://github.com/rust-lang/rust/issues/73014
#[inline]
pub fn default<T: Default>() -> T {
    Default::default()
}

#[cfg(test)]
mod test {

    #[test]
    fn line_endings_are_removed_once() {
        for (input, expected) in [
            ("secret\n", "secret"),
            ("secret\r\n", "secret"),
            ("secret", "secret"),
            ("secret\r", "secret\r"),
            ("secret\n\n", "secret\n"),
            ("", ""),
        ] {
            let mut value = input.to_string();
            remove_line_ending(&mut value);
            assert_eq!(value, expected);
        }
    }

    use super::*;
    use jiff::fmt::rfc2822::DateTimePrinter;

    #[test]
    fn timedate_and_tag_parsing() {
        // full RFC2822144
        let now = Timestamp::now();
        let input = DateTimePrinter::new().timestamp_to_string(&now).unwrap();
        let output = parse_datetime(Some(&input)).unwrap();
        assert_eq!(now.strftime("%FT%T.000000Z").to_string(), output); // no fractional seconds
        assert_eq!(parse_tag(Some(&input)), None);

        // full RFC23339
        let now = Timestamp::now();
        let input = now.display_with_offset(Offset::UTC).to_string();
        let output = parse_datetime(Some(&input)).unwrap();
        assert_eq!(now.strftime(ISO8601).to_string(), output);
        assert_eq!(parse_tag(Some(&input)), None);

        // ISO8601 with Z offset
        let input = Some("2021-07-27T18:34:23.270824Z");
        let expected = Some("2021-07-27T18:34:23.270824Z".into());
        assert_eq!(parse_datetime(input), expected);
        assert_eq!(parse_tag(input), None);

        // other time zones are converted to UTC
        let expected = Some("2021-07-27T22:00:00.000000Z".into());
        let input = Some("2021-07-27T18:00:00-04:00");
        assert_eq!(parse_datetime(input), expected);
        let input = Some("Tue, 27 Jul 2021 18:00:00 -0400");
        assert_eq!(parse_datetime(input), expected);

        // ISO8601 - missing trailing Z
        let input = "2021-07-27T18:34:23.270824";
        let output = parse_datetime(Some(input));
        assert!(output.unwrap().contains(input));
        assert_eq!(parse_tag(Some(input)), None);

        // time only, without milliseconds
        let input = Some("02:04:08");
        let output = parse_datetime(input).unwrap();
        assert!(output.contains("02:04:08"));
        assert_eq!(parse_tag(input), None);

        // time only, with milliseconds
        let input = Some("03:05:12.345");
        let output = parse_datetime(input).unwrap();
        assert!(output.contains("T03:05:12.345"));
        assert_eq!(parse_tag(input), None);

        // full date (no time)
        let input = Some("2020-02-02");
        let output = parse_datetime(input).unwrap();
        assert!(output.contains("2020-02-02"));
        assert_eq!(parse_tag(input), None);

        // last supported date, used for "no end date"
        let input = Some("9999-12-31");
        let expected = Some("9999-12-31T00:00:00.000000Z".into());
        assert_eq!(parse_datetime(input), expected);

        // looks like a date, but is a valid tag name
        for input in ["20210727", "2021-07", "20210727T183423Z"] {
            assert_eq!(parse_datetime(Some(input)), None);
            assert_eq!(parse_tag(Some(input)), Some(input.to_string()));
        }

        // US date with slashes
        let input = Some("01/19/2021");
        let output = parse_datetime(input).unwrap();
        assert!(output.contains("2021-01-19"));
        assert_eq!(parse_tag(input), None);

        // US date with dashes
        let input = Some("01-19-2021");
        let output = parse_datetime(input).unwrap();
        assert!(output.contains("2021-01-19"));
        assert_eq!(parse_tag(input), None);

        // unfortunately, it lets this through too!
        let input = Some("this is bogus");
        let expected = input.map(String::from);
        assert_eq!(parse_datetime(input), None);
        assert_eq!(parse_tag(input), expected);

        // finally, no option given
        assert_eq!(parse_datetime(None), None);
        assert_eq!(parse_tag(None), None);
    }
}
