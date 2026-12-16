//! Reads and writes YAML. Everything in the CLI goes through here, so the options are the same.
use serde::{Deserialize, Serialize};
use serde_saphyr::{DuplicateKeyPolicy, MergeKeyPolicy};
use std::error;
use std::fmt;

#[derive(Clone, Debug)]
pub struct Error(String);

impl error::Error for Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Reads YAML text, treating unusual input the way earlier CLI versions did.
pub fn from_str<'de, T: Deserialize<'de>>(text: &'de str) -> Result<T, Error> {
    let options = serde_saphyr::options! {
        // snippets quote lines from the file, which may contain API keys
        with_snippet: false,
        duplicate_keys: DuplicateKeyPolicy::PassThrough,
        merge_keys: MergeKeyPolicy::AsOrdinary,
        strict_booleans: true,
        null_as_string: true,
        allow_numeric_underscores: false,
        lowercase_radix_prefixes_only: true,
    };
    // adds the name of the setting to the error, e.g. `profiles.default.request_timeout`
    let mut path_error = None;
    serde_saphyr::with_deserializer_from_str_with_options(text, options, |deserializer| {
        serde_path_to_error::deserialize(deserializer).map_err(|e| {
            path_error = Some(e.to_string());
            e.into_inner()
        })
    })
    .map_err(|e| Error(path_error.unwrap_or_else(|| e.to_string())))
}

/// Writes a YAML document, starting with a `---` line.
pub fn to_string<T: Serialize>(value: &T) -> Result<String, Error> {
    let options = serde_saphyr::ser_options! {
        compact_list_indent: false,
        // keep each value on one line
        prefer_block_scalars: false,
    };
    serde_saphyr::to_string_with_options(value, options)
        .map(|text| format!("---\n{text}"))
        .map_err(|e| Error(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn strings_stay_strings() {
        // these would be read as another type, or not at all, without quotes
        let values = [
            "",
            " ",
            "~",
            "null",
            "true",
            "no",
            "012",
            "0x1F",
            "0o17",
            "1e3",
            "1_000",
            ".5",
            "2021-01-01",
            "12:30:45",
            "- a",
            "a: b",
            "a #b",
            "#",
            "\"a\"",
            "it's",
            "{a}",
            "*a",
            "&a",
            "!a",
            "a\nb\n",
            "\n",
            "\t",
            "caf\u{e9}",
            "\\n",
            "---",
            "<<",
        ];
        let data: BTreeMap<_, _> = values
            .iter()
            .map(|v| (v.to_string(), v.to_string()))
            .collect();
        let text = to_string(&data).unwrap();
        assert_eq!(from_str::<BTreeMap<String, String>>(&text).unwrap(), data);
        // one line for each value, after the `---`
        assert_eq!(text.lines().count(), values.len() + 1);
    }

    #[test]
    fn errors_do_not_quote_the_file() {
        let text = "a:\n  api_key: SECRET\n  b: \"unclosed\n";
        let error = from_str::<BTreeMap<String, BTreeMap<String, String>>>(text).unwrap_err();
        assert!(error.to_string().contains("line 3"));
        assert!(!error.to_string().contains("SECRET"));
        let text = "api_key: SECRET\nb: text";
        let error = from_str::<BTreeMap<String, bool>>(text).unwrap_err();
        assert!(!error.to_string().contains("SECRET"));
        assert!(error.to_string().starts_with("api_key: "));
    }
}
