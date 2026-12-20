use anyhow::Result;
use itertools::Itertools;
use serde::{Deserialize, Serialize};

use crate::config::{
    defaults,
    theme::{
        properties::{
            Property,
            PropertyFile,
            PropertyKind,
            PropertyKindFile,
            PropertyKindFileOrText,
            SongPropertyFile,
            StatusPropertyFile,
            WidgetPropertyFile,
        },
        style::{Modifiers, StyleFile},
    },
};

#[derive(Debug, Default, Clone)]
pub struct HeaderConfigRow {
    pub left: Vec<Property<PropertyKind>>,
    pub center: Vec<Property<PropertyKind>>,
    pub right: Vec<Property<PropertyKind>>,
}

#[derive(Debug, Clone)]
pub struct HeaderConfig {
    pub rows: Vec<HeaderConfigRow>,
}

impl Default for HeaderConfig {
    fn default() -> Self {
        HeaderConfigFile::default()
            .try_into()
            .expect("Default HeaderConfigFile should convert successfully")
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HeaderConfigRowFile {
    pub(super) left: Vec<PropertyFile<PropertyKindFile>>,
    pub(super) center: Vec<PropertyFile<PropertyKindFile>>,
    pub(super) right: Vec<PropertyFile<PropertyKindFile>>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HeaderConfigFile {
    pub(super) rows: Vec<HeaderConfigRowFile>,
}

impl Default for HeaderConfigFile {
    fn default() -> Self {
        Self {
            rows: vec![
                HeaderConfigRowFile {
                    left: vec![
                        PropertyFile {
                            kind: PropertyKindFileOrText::Text("[".to_string()),
                            style: Some(StyleFile {
                                fg: Some("yellow".to_string()),
                                bg: None,
                                modifiers: Some(Modifiers::Bold),
                            }),
                            default: None,
                        },
                        PropertyFile {
                            kind: PropertyKindFileOrText::Property(PropertyKindFile::Status(
                                StatusPropertyFile::StateV2 {
                                    playing_label: defaults::default_playing_label(),
                                    paused_label: defaults::default_paused_label(),
                                    stopped_label: defaults::default_stopped_label(),
                                    playing_style: None,
                                    paused_style: None,
                                    stopped_style: None,
                                },
                            )),
                            style: Some(StyleFile {
                                fg: Some("yellow".to_string()),
                                bg: None,
                                modifiers: Some(Modifiers::Bold),
                            }),
                            default: None,
                        },
                        PropertyFile {
                            kind: PropertyKindFileOrText::Text("]".to_string()),
                            style: Some(StyleFile {
                                fg: Some("yellow".to_string()),
                                bg: None,
                                modifiers: Some(Modifiers::Bold),
                            }),
                            default: None,
                        },
                    ],
                    center: vec![PropertyFile {
                        kind: PropertyKindFileOrText::Property(PropertyKindFile::Song(
                            SongPropertyFile::Title,
                        )),
                        default: Some(Box::new(PropertyFile {
                            kind: PropertyKindFileOrText::Text("No Song".to_string()),
                            style: Some(StyleFile {
                                fg: None,
                                bg: None,
                                modifiers: Some(Modifiers::Bold),
                            }),
                            default: None,
                        })),
                        style: Some(StyleFile {
                            fg: None,
                            bg: None,
                            modifiers: Some(Modifiers::Bold),
                        }),
                    }],
                    right: vec![
                        PropertyFile {
                            kind: PropertyKindFileOrText::Property(PropertyKindFile::Widget(
                                WidgetPropertyFile::ScanStatus,
                            )),
                            style: Some(StyleFile {
                                fg: Some("blue".to_string()),
                                bg: None,
                                modifiers: None,
                            }),
                            default: None,
                        },
                        PropertyFile {
                            kind: PropertyKindFileOrText::Property(PropertyKindFile::Widget(
                                WidgetPropertyFile::Volume,
                            )),
                            style: Some(StyleFile {
                                fg: Some("blue".to_string()),
                                bg: None,
                                modifiers: None,
                            }),
                            default: None,
                        },
                    ],
                },
                HeaderConfigRowFile {
                    left: vec![
                        PropertyFile {
                            kind: PropertyKindFileOrText::Property(PropertyKindFile::Status(
                                StatusPropertyFile::Elapsed,
                            )),
                            default: None,
                            style: None,
                        },
                        PropertyFile {
                            kind: PropertyKindFileOrText::Text(" / ".to_string()),
                            default: None,
                            style: None,
                        },
                        PropertyFile {
                            kind: PropertyKindFileOrText::Property(PropertyKindFile::Status(
                                StatusPropertyFile::Duration,
                            )),
                            default: None,
                            style: None,
                        },
                        PropertyFile {
                            kind: PropertyKindFileOrText::Text(" (".to_string()),
                            default: None,
                            style: None,
                        },
                        PropertyFile {
                            kind: PropertyKindFileOrText::Property(PropertyKindFile::Status(
                                StatusPropertyFile::Bitrate,
                            )),
                            default: None,
                            style: None,
                        },
                        PropertyFile {
                            kind: PropertyKindFileOrText::Text(" kbps)".to_string()),
                            default: None,
                            style: None,
                        },
                    ],
                    center: vec![
                        PropertyFile {
                            kind: PropertyKindFileOrText::Property(PropertyKindFile::Song(
                                SongPropertyFile::Artist,
                            )),
                            default: Some(Box::new(PropertyFile {
                                kind: PropertyKindFileOrText::Text("Unknown".to_string()),
                                style: Some(StyleFile {
                                    fg: Some("yellow".to_string()),
                                    bg: None,
                                    modifiers: Some(Modifiers::Bold),
                                }),
                                default: None,
                            })),
                            style: Some(StyleFile {
                                fg: Some("yellow".to_string()),
                                bg: None,
                                modifiers: Some(Modifiers::Bold),
                            }),
                        },
                        PropertyFile {
                            kind: PropertyKindFileOrText::Text(" - ".to_string()),
                            style: None,
                            default: None,
                        },
                        PropertyFile {
                            kind: PropertyKindFileOrText::Property(PropertyKindFile::Song(
                                SongPropertyFile::Album,
                            )),
                            default: Some(Box::new(PropertyFile {
                                kind: PropertyKindFileOrText::Text("Unknown Album".to_string()),
                                style: None,
                                default: None,
                            })),
                            style: None,
                        },
                    ],
                    right: vec![PropertyFile {
                        kind: PropertyKindFileOrText::Property(PropertyKindFile::Widget(
                            WidgetPropertyFile::States {
                                active_style: Some(StyleFile {
                                    fg: Some("white".to_string()),
                                    bg: None,
                                    modifiers: Some(Modifiers::Bold),
                                }),
                                separator_style: Some(StyleFile {
                                    fg: Some("white".to_string()),
                                    bg: None,
                                    modifiers: None,
                                }),
                            },
                        )),
                        style: Some(StyleFile {
                            fg: Some("dark_gray".to_string()),
                            bg: None,
                            modifiers: None,
                        }),
                        default: None,
                    }],
                },
            ],
        }
    }
}

impl TryFrom<HeaderConfigFile> for HeaderConfig {
    type Error = anyhow::Error;

    fn try_from(value: HeaderConfigFile) -> Result<Self, Self::Error> {
        let rows: Vec<_> = value
            .rows
            .into_iter()
            .map(|row| -> Result<_> {
                let left = row
                    .left
                    .into_iter()
                    .map(TryInto::<Property<PropertyKind>>::try_into)
                    .collect::<Result<Vec<_>>>()?;
                let center = row
                    .center
                    .into_iter()
                    .map(TryInto::<Property<PropertyKind>>::try_into)
                    .collect::<Result<Vec<_>>>()?;
                let right = row
                    .right
                    .into_iter()
                    .map(TryInto::<Property<PropertyKind>>::try_into)
                    .collect::<Result<Vec<_>>>()?;

                Ok(HeaderConfigRow { left, center, right })
            })
            .try_collect()?;

        Ok(Self { rows })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::config::theme::{
        properties::{PropertyFile, PropertyKindFile, PropertyKindFileOrText},
        style::StyleFile,
    };

    #[test]
    fn default_runtime_header_matches_default_file_header_shape() {
        let runtime_default = HeaderConfig::default();
        let converted_from_file: HeaderConfig = HeaderConfigFile::default().try_into().unwrap();

        assert_eq!(runtime_default.rows.len(), converted_from_file.rows.len());
        assert_eq!(runtime_default.rows[0].left.len(), converted_from_file.rows[0].left.len());
        assert_eq!(
            runtime_default.rows[0].center.len(),
            converted_from_file.rows[0].center.len()
        );
        assert_eq!(
            runtime_default.rows[0].right.len(),
            converted_from_file.rows[0].right.len()
        );
    }

    #[test]
    fn conversion_accepts_empty_rows() {
        let cfg = HeaderConfigFile { rows: vec![] };
        let converted: HeaderConfig = cfg.try_into().unwrap();
        assert!(converted.rows.is_empty());
    }

    #[test]
    fn conversion_propagates_nested_property_errors() {
        let cfg = HeaderConfigFile {
            rows: vec![HeaderConfigRowFile {
                left: vec![PropertyFile {
                    kind: PropertyKindFileOrText::Text("x".to_string()),
                    style: Some(StyleFile {
                        fg: Some("definitely-not-a-color".to_string()),
                        bg: None,
                        modifiers: None,
                    }),
                    default: None,
                }],
                center: vec![PropertyFile::property(PropertyKindFile::Song(SongPropertyFile::Title))],
                right: vec![],
            }],
        };

        let err = HeaderConfig::try_from(cfg).unwrap_err();
        assert!(err.to_string().contains("color"));
    }

    #[test]
    fn row_deserialization_requires_all_sections() {
        let raw = r#"{"rows":[{"left":[],"right":[]}]}"#;
        let err = serde_json::from_str::<HeaderConfigFile>(raw).unwrap_err();
        assert!(err.to_string().contains("center"));
    }
}
