use anyhow::Result;
use ratatui::style::{Color, Style};
use serde::{Deserialize, Serialize};

use super::{StyleFile, style::ToConfigOr};

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct VolumeSliderConfig {
    /// Symbols for the volume slider
    /// First symbol is used for the start boundary of the volume slider when
    /// present
    /// Second symbol is used for the filled part of the volume slider
    /// Third symbol is used for the thumb
    /// Fourth symbol is used for the empty part of the volume slider
    /// Fifth symbol is used for the end boundary of the volume slider when
    /// present
    pub symbols: Symbols,
    /// Style for the filled part of the volume slider
    /// Falls back to blue for foreground and default color for background
    pub filled_style: Style,
    /// Thumb at the end of the filled part of the volume slider
    /// Falls back to blue for foreground and default color for background
    pub thumb_style: Style,
    /// Style for the empty part of the volume slider
    /// Falls back to gray for foreground and default color for background
    pub track_style: Style,
}

impl Default for VolumeSliderConfig {
    fn default() -> Self {
        VolumeSliderConfigFile::default()
            .into_config()
            .expect("Default VolumeSliderConfigFile should convert successfully")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VolumeSliderConfigFile {
    #[serde(default)]
    pub symbols: Symbols,
    pub track_style: Option<StyleFile>,
    pub filled_style: Option<StyleFile>,
    pub thumb_style: Option<StyleFile>,
}

#[derive(Debug, Clone, Hash, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Symbols {
    pub start: Option<String>,
    pub filled: String,
    pub thumb: String,
    pub track: String,
    pub end: Option<String>,
}

impl Default for Symbols {
    fn default() -> Symbols {
        Symbols {
            start: Some("♪".to_owned()),
            filled: "─".to_owned(),
            thumb: "●".to_owned(),
            track: "─".to_owned(),
            end: Some("♫".to_owned()),
        }
    }
}

impl Default for VolumeSliderConfigFile {
    fn default() -> Self {
        Self {
            symbols: Symbols::default(),
            filled_style: Some(StyleFile {
                fg: Some("blue".to_string()),
                bg: None,
                modifiers: None,
            }),
            thumb_style: Some(StyleFile {
                fg: Some("blue".to_string()),
                bg: None,
                modifiers: None,
            }),
            track_style: Some(StyleFile {
                fg: Some("dark_gray".to_string()),
                bg: None,
                modifiers: None,
            }),
        }
    }
}

impl VolumeSliderConfigFile {
    pub fn into_config(self) -> Result<VolumeSliderConfig> {
        Ok(VolumeSliderConfig {
            symbols: self.symbols,
            filled_style: self.filled_style.to_config_or(Some(Color::Blue), None)?,
            thumb_style: self.thumb_style.to_config_or(Some(Color::Blue), None)?,
            track_style: self.track_style.to_config_or(Some(Color::DarkGray), None)?,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::needless_pass_by_value)]
mod tests {
    use ratatui::style::{Color as RC, Modifier as RM};
    use test_case::test_case;

    use crate::config::theme::{
        Style,
        StyleFile,
        style::Modifiers,
        volume_slider::{Symbols, VolumeSliderConfig, VolumeSliderConfigFile},
    };

    #[test]
    fn runtime_default_matches_file_default() {
        let runtime_default = VolumeSliderConfig::default();
        let file_default = VolumeSliderConfigFile::default().into_config().unwrap();

        assert_eq!(runtime_default.symbols, file_default.symbols);
        assert_eq!(runtime_default.filled_style, file_default.filled_style);
        assert_eq!(runtime_default.thumb_style, file_default.thumb_style);
        assert_eq!(runtime_default.track_style, file_default.track_style);
    }

    #[test]
    fn symbols_are_preserved_with_optional_boundaries() {
        let input = VolumeSliderConfigFile {
            symbols: Symbols {
                start: None,
                filled: "=".to_string(),
                thumb: "o".to_string(),
                track: ".".to_string(),
                end: None,
            },
            ..Default::default()
        };

        let result = input.into_config().unwrap();

        assert_eq!(result.symbols.start, None);
        assert_eq!(result.symbols.filled, "=");
        assert_eq!(result.symbols.thumb, "o");
        assert_eq!(result.symbols.track, ".");
        assert_eq!(result.symbols.end, None);
    }

    #[test]
    fn invalid_style_color_propagates_error() {
        let input = VolumeSliderConfigFile {
            filled_style: Some(StyleFile {
                fg: Some("definitely-not-a-color".to_string()),
                bg: None,
                modifiers: None,
            }),
            ..Default::default()
        };

        let err = input.into_config().unwrap_err();
        assert!(err.to_string().contains("Invalid color format"));
    }

    #[test]
    fn invalid_thumb_style_color_propagates_error() {
        let input = VolumeSliderConfigFile {
            thumb_style: Some(StyleFile {
                fg: Some("definitely-not-a-color".to_string()),
                bg: None,
                modifiers: None,
            }),
            ..Default::default()
        };

        let err = input.into_config().unwrap_err();
        assert!(err.to_string().contains("Invalid color format"));
    }

    #[test]
    fn invalid_track_style_color_propagates_error() {
        let input = VolumeSliderConfigFile {
            track_style: Some(StyleFile {
                fg: Some("definitely-not-a-color".to_string()),
                bg: None,
                modifiers: None,
            }),
            ..Default::default()
        };

        let err = input.into_config().unwrap_err();
        assert!(err.to_string().contains("Invalid color format"));
    }

    #[test_case(Modifiers::Bold,       RM::BOLD; "bold")]
    #[test_case(Modifiers::Dim,        RM::DIM; "dim")]
    #[test_case(Modifiers::Italic,     RM::ITALIC; "italic")]
    #[test_case(Modifiers::Underlined, RM::UNDERLINED; "underlined")]
    #[test_case(Modifiers::Reversed,   RM::REVERSED; "reversed")]
    #[test_case(Modifiers::CrossedOut, RM::CROSSED_OUT; "crossed out")]
    fn filled_modifiers(input: Modifiers, expected: RM) {
        let input = VolumeSliderConfigFile {
            filled_style: Some(StyleFile { fg: None, bg: None, modifiers: Some(input) }),
            ..Default::default()
        };

        let result = input.into_config().unwrap();

        assert_eq!(
            result.filled_style.add_modifier,
            Style::default().add_modifier(expected).add_modifier
        );
    }

    #[test]
    fn symbols_deserialize_with_defaults() {
        let parsed: Symbols = serde_json::from_str("{}").expect("valid json");
        assert_eq!(parsed, Symbols::default());
    }

    #[test_case(None,         None,         Style::default().fg(RC::Blue)                ; "uses default colors")]
    #[test_case(Some("none"), Some("none"), Style::default().fg(RC::Blue)                ; "uses default colors when whole value is None")]
    #[test_case(Some("red"),  Some("blue"), Style::default().fg(RC::Red).bg(RC::Blue)    ; "correctly maps provided colors")]
    #[test_case(Some("cyan"), None,         Style::default().fg(RC::Cyan)                ; "correctly maps when only fg is provided")]
    #[test_case(None,         Some("gray"), Style::default().fg(RC::Blue).bg(RC::Gray)   ; "correctly maps when only bg is provided")]
    fn filled_colors_test(c1: Option<&str>, c2: Option<&str>, expected: Style) {
        let input = VolumeSliderConfigFile {
            filled_style: match (c1, c2) {
                (Some("none"), Some("none")) => None,
                (Some(c1), Some(c2)) => Some(StyleFile {
                    fg: Some(c1.to_string()),
                    bg: Some(c2.to_string()),
                    modifiers: None,
                }),
                (Some(c1), None) => {
                    Some(StyleFile { fg: Some(c1.to_string()), bg: None, modifiers: None })
                }
                (None, Some(c2)) => {
                    Some(StyleFile { fg: None, bg: Some(c2.to_string()), modifiers: None })
                }
                (None, None) => Some(StyleFile { fg: None, bg: None, modifiers: None }),
            },
            ..Default::default()
        };

        let result = input.into_config().unwrap().filled_style;

        assert_eq!(result, expected);
    }

    #[test_case(None,         None,         Style::default().fg(RC::Blue)                ; "uses default colors")]
    #[test_case(Some("none"), Some("none"), Style::default().fg(RC::Blue)                ; "uses default colors when whole value is None")]
    #[test_case(Some("red"),  Some("blue"), Style::default().fg(RC::Red).bg(RC::Blue)    ; "correctly maps provided colors")]
    #[test_case(Some("cyan"), None,         Style::default().fg(RC::Cyan)                ; "correctly maps when only fg is provided")]
    #[test_case(None,         Some("gray"), Style::default().fg(RC::Blue).bg(RC::Gray)   ; "correctly maps when only bg is provided")]
    fn thumb_colors_test(c1: Option<&str>, c2: Option<&str>, expected: Style) {
        let input = VolumeSliderConfigFile {
            thumb_style: match (c1, c2) {
                (Some("none"), Some("none")) => None,
                (Some(c1), Some(c2)) => Some(StyleFile {
                    fg: Some(c1.to_string()),
                    bg: Some(c2.to_string()),
                    modifiers: None,
                }),
                (Some(c1), None) => {
                    Some(StyleFile { fg: Some(c1.to_string()), bg: None, modifiers: None })
                }
                (None, Some(c2)) => {
                    Some(StyleFile { fg: None, bg: Some(c2.to_string()), modifiers: None })
                }
                (None, None) => Some(StyleFile { fg: None, bg: None, modifiers: None }),
            },
            ..Default::default()
        };

        let result = input.into_config().unwrap().thumb_style;

        assert_eq!(result, expected);
    }

    #[test_case(None,         None,         Style::default().fg(RC::DarkGray)             ; "uses default colors")]
    #[test_case(Some("none"), Some("none"), Style::default().fg(RC::DarkGray)             ; "uses default colors when whole value is None")]
    #[test_case(Some("red"),  Some("blue"), Style::default().fg(RC::Red).bg(RC::Blue)     ; "correctly maps provided colors")]
    #[test_case(Some("cyan"), None,         Style::default().fg(RC::Cyan)                 ; "correctly maps when only fg is provided")]
    #[test_case(None,         Some("gray"), Style::default().fg(RC::DarkGray).bg(RC::Gray); "correctly maps when only bg is provided")]
    fn track_colors_test(c1: Option<&str>, c2: Option<&str>, expected: Style) {
        let input = VolumeSliderConfigFile {
            track_style: match (c1, c2) {
                (Some("none"), Some("none")) => None,
                (Some(c1), Some(c2)) => Some(StyleFile {
                    fg: Some(c1.to_string()),
                    bg: Some(c2.to_string()),
                    modifiers: None,
                }),
                (Some(c1), None) => {
                    Some(StyleFile { fg: Some(c1.to_string()), bg: None, modifiers: None })
                }
                (None, Some(c2)) => {
                    Some(StyleFile { fg: None, bg: Some(c2.to_string()), modifiers: None })
                }
                (None, None) => Some(StyleFile { fg: None, bg: None, modifiers: None }),
            },
            ..Default::default()
        };

        let result = input.into_config().unwrap().track_style;

        assert_eq!(result, expected);
    }
}
