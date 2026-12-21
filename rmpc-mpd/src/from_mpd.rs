use crate::errors::MpdError;

pub trait FromMpd
where
    Self: std::marker::Sized,
{
    fn next_internal(&mut self, key: &str, value: String) -> Result<LineHandled, MpdError>;

    fn next(&mut self, line: String) -> Result<(), MpdError> {
        let (key, value) = split_line(line)?;
        match self.next_internal(key.to_lowercase().as_str(), value)? {
            LineHandled::Yes => {}
            LineHandled::No { value } => {
                log::warn!(key = key.as_str(), value = value.as_str(); "Encountered unknown key/value pair");
            }
        }
        Ok(())
    }
}

pub fn split_line(mut line: String) -> Result<(String, String), MpdError> {
    let delim_idx = match line.find(':') {
        Some(val) => val,
        None => return Err(MpdError::ValueExpected(line)),
    };
    let mut value = line.split_off(delim_idx);
    value.remove(0);
    // Keep MPD parsing behavior stable: strip at most one leading ASCII space
    // after the `:` delimiter, preserving any additional whitespace verbatim.
    if value.starts_with(' ') {
        value.remove(0);
    }

    Ok((line, value))
}

pub enum LineHandled {
    Yes,
    No { value: String },
}

pub trait ParseErrorExt {
    fn logerr(self, key: &str, value: &str) -> Self;
}

impl<T: std::str::FromStr> ParseErrorExt for Result<T, anyhow::Error> {
    fn logerr(self, key: &str, value: &str) -> Self {
        if self.is_err() {
            log::error!(key, value; "Failed to parse value");
        }
        self
    }
}
impl<T: std::str::FromStr> ParseErrorExt for Result<T, std::num::ParseFloatError> {
    fn logerr(self, key: &str, value: &str) -> Self {
        if self.is_err() {
            log::error!(key, value; "Failed to parse value");
        }
        self
    }
}
impl<T: std::str::FromStr> ParseErrorExt for Result<T, std::num::ParseIntError> {
    fn logerr(self, key: &str, value: &str) -> Self {
        if self.is_err() {
            log::error!(key, value; "Failed to parse value");
        }
        self
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{FromMpd, LineHandled, split_line};
    use crate::errors::MpdError;

    #[derive(Default)]
    struct RecordingParser {
        seen_key: Option<String>,
        seen_value: Option<String>,
        outcome: Option<Result<LineHandled, MpdError>>,
    }

    impl FromMpd for RecordingParser {
        fn next_internal(&mut self, key: &str, value: String) -> Result<LineHandled, MpdError> {
            self.seen_key = Some(key.to_string());
            self.seen_value = Some(value.clone());
            self.outcome.take().unwrap_or(Ok(LineHandled::No { value }))
        }
    }

    #[test]
    fn split_line_parses_key_and_value() {
        assert_eq!(
            split_line("Artist: Bjork".to_string()),
            Ok(("Artist".to_string(), "Bjork".to_string()))
        );
    }

    #[test]
    fn split_line_rejects_missing_delimiter() {
        assert_eq!(
            split_line("Artist Bjork".to_string()),
            Err(MpdError::ValueExpected("Artist Bjork".to_string()))
        );
    }

    #[test]
    fn split_line_preserves_additional_leading_whitespace() {
        assert_eq!(
            split_line("Artist:  Bjork".to_string()),
            Ok(("Artist".to_string(), " Bjork".to_string()))
        );
    }

    #[test]
    fn split_line_keeps_tabs_after_delimiter() {
        assert_eq!(
            split_line("Artist:\tBjork".to_string()),
            Ok(("Artist".to_string(), "\tBjork".to_string()))
        );
    }

    #[test]
    fn split_line_splits_at_first_colon() {
        assert_eq!(
            split_line("key:value:more".to_string()),
            Ok(("key".to_string(), "value:more".to_string()))
        );
    }

    #[test]
    fn next_lowercases_key_before_next_internal() {
        let mut parser = RecordingParser::default();
        parser.next("ArTiSt: Bjork".to_string()).unwrap();

        assert_eq!(parser.seen_key, Some("artist".to_string()));
        assert_eq!(parser.seen_value, Some("Bjork".to_string()));
    }

    #[test]
    fn next_ignores_line_handled_no_as_success() {
        let mut parser = RecordingParser {
            outcome: Some(Ok(LineHandled::No {
                value: "ignored".to_string(),
            })),
            ..Default::default()
        };

        assert!(parser.next("Artist: Bjork".to_string()).is_ok());
    }

    #[test]
    fn next_propagates_next_internal_errors() {
        let mut parser = RecordingParser {
            outcome: Some(Err(MpdError::Generic("boom".to_string()))),
            ..Default::default()
        };

        assert_eq!(
            parser.next("Artist: Bjork".to_string()),
            Err(MpdError::Generic("boom".to_string()))
        );
    }
}
