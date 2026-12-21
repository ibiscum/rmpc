use std::{collections::HashMap, time::Duration};

use anyhow::Context;
use jiff::Timestamp;
use serde::Serialize;

use super::metadata_tag::MetadataTag;
use crate::{
    errors::MpdError,
    from_mpd::{FromMpd, LineHandled, ParseErrorExt},
};

#[derive(Default, Serialize, PartialEq, Eq, Clone)]
pub struct Song {
    pub id: u32,
    pub file: String,
    pub duration: Option<Duration>,
    pub metadata: HashMap<String, MetadataTag>,
    pub last_modified: Timestamp,
    // Option because it is present from mpd 0.24 onwards
    pub added: Option<Timestamp>,
}

impl Song {
    pub fn samplerate(&self) -> Option<u32> {
        self.metadata.get("format").and_then(|audio| super::parse_audio_format(audio.first()).0)
    }

    pub fn bits(&self) -> Option<u32> {
        self.metadata.get("format").and_then(|audio| super::parse_audio_format(audio.first()).1)
    }

    pub fn channels(&self) -> Option<u32> {
        self.metadata.get("format").and_then(|audio| super::parse_audio_format(audio.first()).2)
    }
}

impl std::fmt::Debug for Song {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Song {{ file: {}, title: {:?}, artist: {:?}, id: {}, track: {:?} }}",
            self.file,
            self.metadata.get("title"),
            self.metadata.get("artist"),
            self.id,
            self.metadata.get("track")
        )
    }
}

impl FromMpd for Song {
    fn next_internal(&mut self, key: &str, mut value: String) -> Result<LineHandled, MpdError> {
        match key {
            "file" => self.file = value,
            "id" => self.id = value.parse().logerr(key, &value)?,
            "duration" => {
                let parsed = value.parse::<f64>().logerr(key, &value)?;
                if !parsed.is_finite() || parsed.is_sign_negative() {
                    log::error!(key, value = value.as_str(); "Received unsupported value");
                    return Err(MpdError::Parse(format!("Unsupported duration value '{value}'")));
                }
                self.duration = Some(Duration::from_secs_f64(parsed));
            }
            "time" => {} // deprecated or ignored
            "last-modified" => {
                self.last_modified =
                    value.parse().context("Failed to parse date").logerr(key, &value)?;
            }
            "added" => {
                self.added =
                    Some(value.parse().context("Failed to parse date").logerr(key, &value)?);
            }
            key => {
                self.metadata
                    .entry(key.to_owned())
                    .and_modify(|present| match present {
                        MetadataTag::Single(current) => {
                            *present = MetadataTag::Multiple(vec![
                                std::mem::take(current),
                                std::mem::take(&mut value),
                            ]);
                        }
                        MetadataTag::Multiple(items) => {
                            items.push(std::mem::take(&mut value));
                        }
                    })
                    .or_insert(MetadataTag::Single(value));
            }
        }
        Ok(LineHandled::Yes)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::time::Duration;

    use rstest::rstest;

    use super::Song;
    use crate::{
        commands::metadata_tag::MetadataTag,
        from_mpd::{FromMpd, LineHandled},
    };

    // Same grammar as the status "audio" field; songs carry it in the
    // "Format" metadata key. See the table in status.rs for the source of
    // the strings.
    #[rstest]
    #[case("44100:16:2", Some(44100), Some(16), Some(2))]
    #[case("44100:f:2", Some(44100), None, Some(2))]
    #[case("dsd64:2", Some(2_822_400), Some(1), Some(2))]
    #[case("384000:dsd:2", Some(3_072_000), Some(1), Some(2))]
    #[case("*:*:*", None, None, None)]
    fn format_metadata_parses(
        #[case] format: &str,
        #[case] samplerate: Option<u32>,
        #[case] bits: Option<u32>,
        #[case] channels: Option<u32>,
    ) {
        let mut song = Song::default();
        song.metadata.insert("format".to_owned(), MetadataTag::Single(format.to_owned()));

        assert_eq!(song.samplerate(), samplerate);
        assert_eq!(song.bits(), bits);
        assert_eq!(song.channels(), channels);
    }

    #[test]
    fn format_metadata_absent() {
        let song = Song::default();

        assert_eq!(song.samplerate(), None);
        assert_eq!(song.bits(), None);
        assert_eq!(song.channels(), None);
    }

    #[test]
    fn next_internal_parses_core_fields_and_ignores_time() {
        let mut song = Song::default();

        assert!(matches!(
            song.next_internal("file", "music/track.flac".to_string()).unwrap(),
            LineHandled::Yes
        ));
        assert!(matches!(song.next_internal("id", "42".to_string()).unwrap(), LineHandled::Yes));
        assert!(matches!(
            song.next_internal("time", "123".to_string()).unwrap(),
            LineHandled::Yes
        ));
        assert!(matches!(
            song.next_internal("duration", "1.5".to_string()).unwrap(),
            LineHandled::Yes
        ));
        assert!(matches!(
            song.next_internal("last-modified", "2024-01-02T03:04:05Z".to_string()).unwrap(),
            LineHandled::Yes
        ));
        assert!(matches!(
            song.next_internal("added", "2024-01-02T03:05:06Z".to_string()).unwrap(),
            LineHandled::Yes
        ));

        assert_eq!(song.file, "music/track.flac");
        assert_eq!(song.id, 42);
        assert_eq!(song.duration, Some(Duration::from_millis(1500)));
        assert_eq!(
            song.last_modified,
            "2024-01-02T03:04:05Z".parse().expect("timestamp should parse")
        );
        assert_eq!(
            song.added,
            Some("2024-01-02T03:05:06Z".parse().expect("timestamp should parse"))
        );
    }

    #[test]
    fn next_internal_accumulates_repeated_metadata_values() {
        let mut song = Song::default();

        assert!(matches!(
            song.next_internal("artist", "A".to_string()).unwrap(),
            LineHandled::Yes
        ));
        assert!(matches!(
            song.next_internal("artist", "B".to_string()).unwrap(),
            LineHandled::Yes
        ));
        assert!(matches!(
            song.next_internal("artist", "C".to_string()).unwrap(),
            LineHandled::Yes
        ));

        assert_eq!(
            song.metadata.get("artist"),
            Some(&MetadataTag::Multiple(vec!["A".to_string(), "B".to_string(), "C".to_string()]))
        );
    }

    #[test]
    fn next_internal_rejects_non_finite_or_negative_duration() {
        let mut song = Song::default();

        assert!(song.next_internal("duration", "NaN".to_string()).is_err());
        assert!(song.next_internal("duration", "-1.0".to_string()).is_err());
        assert_eq!(song.duration, None);
    }

    #[test]
    fn next_internal_rejects_invalid_id_and_timestamp() {
        let mut song = Song::default();

        assert!(song.next_internal("id", "invalid".to_string()).is_err());
        assert!(song
            .next_internal("last-modified", "not-a-timestamp".to_string())
            .is_err());
        assert!(song.next_internal("added", "still-not-a-timestamp".to_string()).is_err());
    }
}
