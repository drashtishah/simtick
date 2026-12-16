//! IDs have the same spelling on disk. Keep their roles distinct in Rust.
use serde::{Deserialize, Serialize};
use simtick::{Error, Result};
use std::{fmt, path::Path};

pub(super) fn valid(text: &str) -> bool {
    text.split_once('-').is_some_and(|(time, process)| {
        time.len() == 20
            && !process.is_empty()
            && time
                .bytes()
                .chain(process.bytes())
                .all(|b| b.is_ascii_digit())
    })
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub(super) struct RunId(String);

impl TryFrom<String> for RunId {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        if valid(&text) {
            Ok(Self(text))
        } else {
            Err(Error::new(
                "unknown_run",
                "run",
                text,
                "Use history to find a completed run ID under this --project",
            ))
        }
    }
}

impl AsRef<Path> for RunId {
    fn as_ref(&self) -> &Path {
        Path::new(&self.0)
    }
}

impl fmt::Display for RunId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub(super) struct SearchId(String);

impl TryFrom<String> for SearchId {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        if valid(&text) {
            Ok(Self(text))
        } else {
            Err(super::search::mismatch("search_id"))
        }
    }
}

impl AsRef<Path> for SearchId {
    fn as_ref(&self) -> &Path {
        Path::new(&self.0)
    }
}

impl fmt::Display for SearchId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ids_round_trip_as_strings_and_reject_path_components() {
        let text = "00000000000000000007-9";
        let run = RunId::try_from(text.to_owned()).unwrap();
        let search = SearchId::try_from(text.to_owned()).unwrap();
        assert_eq!(json!(run), text);
        assert_eq!(json!(search), text);
        for bad in [
            "",
            "../other",
            "1-2",
            "00000000000000000007-",
            "00000000000000000007-9/..",
        ] {
            assert!(serde_json::from_value::<RunId>(json!(bad)).is_err());
            assert!(serde_json::from_value::<SearchId>(json!(bad)).is_err());
        }
    }
}
