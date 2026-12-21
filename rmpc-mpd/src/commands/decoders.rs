use anyhow::{Context, anyhow};
use derive_more::{AsMut, AsRef, Into, IntoIterator};
use serde::Serialize;

use crate::{
    errors::MpdError,
    from_mpd::{FromMpd, LineHandled},
};

#[derive(Debug, Serialize, Default, IntoIterator, AsRef, AsMut, Into)]
pub struct Decoders(pub Vec<Decoder>);

#[derive(Debug, Default, Serialize)]
pub struct Decoder {
    pub name: String,
    pub suffixes: Vec<String>,
    pub mime_types: Vec<String>,
}

impl Decoder {
    fn sort(&mut self) {
        self.suffixes.sort();
        self.mime_types.sort();
    }
}

impl FromMpd for Decoders {
    fn next_internal(&mut self, key: &str, value: String) -> Result<LineHandled, MpdError> {
        if key == "plugin" {
            if let Some(last_decoder) = self.0.last_mut() {
                last_decoder.sort();
            }
            self.0.push(Decoder::default());
        }

        self.0
            .last_mut()
            .context(anyhow!(
                "No element in accumulator while parsing Decoders. Key '{key}' Value :'{value}'"
            ))?
            .next_internal(key, value)
    }
}

impl FromMpd for Decoder {
    fn next_internal(&mut self, key: &str, value: String) -> Result<LineHandled, MpdError> {
        match key {
            "plugin" => self.name = value,
            "suffix" => {
                self.suffixes.push(value);
                self.suffixes.sort();
            }
            "mime_type" => {
                self.mime_types.push(value);
                self.mime_types.sort();
            }
            _ => return Ok(LineHandled::No { value }),
        }
        Ok(LineHandled::Yes)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::{Decoder, Decoders};
    use crate::from_mpd::{FromMpd, LineHandled};

    #[test]
    fn decoders_parse_multiple_plugins_and_keep_sorted_lists() {
        let mut decoders = Decoders::default();

        assert!(matches!(
            decoders.next_internal("plugin", "ffmpeg".to_string()).unwrap(),
            LineHandled::Yes
        ));
        assert!(matches!(
            decoders.next_internal("suffix", "mp3".to_string()).unwrap(),
            LineHandled::Yes
        ));
        assert!(matches!(
            decoders.next_internal("suffix", "aac".to_string()).unwrap(),
            LineHandled::Yes
        ));
        assert!(matches!(
            decoders.next_internal("mime_type", "audio/mpeg".to_string()).unwrap(),
            LineHandled::Yes
        ));
        assert!(matches!(
            decoders
                .next_internal("mime_type", "audio/aac".to_string())
                .unwrap(),
            LineHandled::Yes
        ));
        assert!(matches!(
            decoders.next_internal("plugin", "wildmidi".to_string()).unwrap(),
            LineHandled::Yes
        ));
        assert!(matches!(
            decoders.next_internal("suffix", "mid".to_string()).unwrap(),
            LineHandled::Yes
        ));
        assert!(matches!(
            decoders.next_internal("suffix", "kar".to_string()).unwrap(),
            LineHandled::Yes
        ));

        assert_eq!(decoders.0.len(), 2);
        assert_eq!(decoders.0[0].name, "ffmpeg");
        assert_eq!(decoders.0[0].suffixes, vec!["aac".to_string(), "mp3".to_string()]);
        assert_eq!(
            decoders.0[0].mime_types,
            vec!["audio/aac".to_string(), "audio/mpeg".to_string()]
        );
        assert_eq!(decoders.0[1].name, "wildmidi");
        assert_eq!(decoders.0[1].suffixes, vec!["kar".to_string(), "mid".to_string()]);
    }

    #[test]
    fn decoders_error_when_entry_arrives_before_plugin() {
        let mut decoders = Decoders::default();
        assert!(decoders.next_internal("suffix", "mp3".to_string()).is_err());
    }

    #[test]
    fn decoder_unknown_key_returns_no() {
        let mut decoder = Decoder::default();
        let handled = decoder.next_internal("unknown", "value".to_string()).unwrap();
        assert!(matches!(handled, LineHandled::No { value } if value == "value"));
    }
}
