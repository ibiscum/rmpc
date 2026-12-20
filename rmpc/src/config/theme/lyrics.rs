use serde::{Deserialize, Serialize};

use crate::config::theme::properties::Alignment;

#[derive(Debug, Clone)]
pub struct LyricsConfig {
    pub timestamp: bool,
    pub alignment: Alignment,
}

impl Default for LyricsConfig {
    fn default() -> Self {
        LyricsConfigFile::default().into()
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct LyricsConfigFile {
    pub(super) timestamp: bool,
    pub(super) alignment: Alignment,
}

impl Default for LyricsConfigFile {
    fn default() -> Self {
        Self { timestamp: false, alignment: Alignment::Center }
    }
}

impl From<LyricsConfigFile> for LyricsConfig {
    fn from(value: LyricsConfigFile) -> Self {
        LyricsConfig { timestamp: value.timestamp, alignment: value.alignment }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_default_matches_file_default() {
        let runtime_default = LyricsConfig::default();
        let from_file: LyricsConfig = LyricsConfigFile::default().into();

        assert_eq!(runtime_default.timestamp, from_file.timestamp);
        assert_eq!(runtime_default.alignment, from_file.alignment);
    }

    #[test]
    fn conversion_maps_fields() {
        let file = LyricsConfigFile { timestamp: true, alignment: Alignment::Right };
        let got: LyricsConfig = file.into();

        assert!(got.timestamp);
        assert_eq!(got.alignment, Alignment::Right);
    }

    #[test]
    fn serde_defaults_apply_when_fields_are_omitted() {
        let parsed: LyricsConfigFile = serde_json::from_str("{}").expect("valid json");
        let default = LyricsConfigFile::default();

        assert_eq!(parsed, default);
    }
}
