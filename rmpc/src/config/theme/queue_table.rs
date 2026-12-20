use std::num::{ParseFloatError, ParseIntError};

use anyhow::{Context, Result, bail};
use itertools::Itertools;
use ratatui::layout::Constraint;
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;
use thiserror::Error;

use super::{
    StyleFile,
    properties::{
        Alignment,
        Property,
        PropertyFile,
        PropertyKindFileOrText,
        PropertyKindOrText,
        SongProperty,
        SongPropertyFile,
        Transform,
        TransformFile,
    },
    style::ToConfigOr,
};

#[derive(Debug, Clone, Copy)]
pub enum PercentOrLength {
    Percent(u16),
    Length(u16),
    Ratio(f64),
}

impl PercentOrLength {
    pub fn into_constraint(self, parent_size: u16) -> Constraint {
        match self {
            PercentOrLength::Percent(val) => Constraint::Percentage(val),
            PercentOrLength::Length(val) => Constraint::Length(val),
            PercentOrLength::Ratio(val) => {
                Constraint::Length((f64::from(parent_size) * val).round() as u16)
            }
        }
    }
}

#[derive(Error, Debug)]
pub enum ParseSizeError {
    #[error("Invalid size format: '{0}'")]
    ParseIntError(#[from] ParseIntError),
    #[error("Invalid size format: '{0}'")]
    ParseFloatError(#[from] ParseFloatError),
}

impl std::str::FromStr for PercentOrLength {
    type Err = ParseSizeError;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        if s.ends_with('r') {
            Ok(PercentOrLength::Ratio(s.trim_end_matches('r').parse()?))
        } else if s.ends_with('%') {
            Ok(PercentOrLength::Percent(s.trim_end_matches('%').parse()?))
        } else {
            Ok(PercentOrLength::Length(s.parse()?))
        }
    }
}

#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SongTableColumnFile {
    /// Property to display in the column
    /// Can be one of: `Duration`, `Filename`, `Artist`, `AlbumArtist`, `Title`,
    /// `Album`, `Date`, `Genre` or `Comment`
    pub(super) prop: PropertyFile<SongPropertyFile>,
    /// Label to display in the column header
    /// If not set, the property name will be used
    pub(super) label: Option<String>,
    pub(super) label_prop: Option<PropertyFile<SongPropertyFile>>,
    /// Width of the column in percent or fixed length
    pub(super) width_percent: Option<u16>,
    pub(super) width: Option<String>,
    /// Text alignment of the text in the column
    pub(super) alignment: Option<Alignment>,
    pub(super) scroll_speed: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct SongTableColumn {
    pub prop: Property<SongProperty>,
    pub label: Property<SongProperty>,
    pub width: PercentOrLength,
    pub alignment: Alignment,
    pub scroll_speed: Option<u64>,
}

#[derive(Debug)]
pub(super) struct QueueTableColumns(pub Vec<SongTableColumn>);

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct QueueTableColumnsFile(pub Vec<SongTableColumnFile>);

impl Default for QueueTableColumnsFile {
    fn default() -> Self {
        QueueTableColumnsFile(vec![
            SongTableColumnFile {
                prop: PropertyFile {
                    kind: PropertyKindFileOrText::Property(SongPropertyFile::Artist),
                    default: Some(Box::new(PropertyFile {
                        kind: PropertyKindFileOrText::Text("Unknown".to_string()),
                        style: None,
                        default: None,
                    })),
                    style: None,
                },
                label: None,
                label_prop: Some(PropertyFile {
                    kind: PropertyKindFileOrText::Text("Artist".to_string()),
                    default: None,
                    style: None,
                }),
                width_percent: None,
                width: Some("20%".to_string()),
                alignment: None,
                scroll_speed: None,
            },
            SongTableColumnFile {
                prop: PropertyFile {
                    kind: PropertyKindFileOrText::Property(SongPropertyFile::Title),
                    default: Some(Box::new(PropertyFile {
                        kind: PropertyKindFileOrText::Text("Unknown".to_string()),
                        style: None,
                        default: None,
                    })),
                    style: None,
                },
                label: None,
                label_prop: Some(PropertyFile {
                    kind: PropertyKindFileOrText::Text("Title".to_string()),
                    default: None,
                    style: None,
                }),
                width_percent: None,
                width: Some("35%".to_string()),
                alignment: None,
                scroll_speed: None,
            },
            SongTableColumnFile {
                prop: PropertyFile {
                    kind: PropertyKindFileOrText::Property(SongPropertyFile::Album),
                    default: Some(Box::new(PropertyFile {
                        kind: PropertyKindFileOrText::Text("Unknown Album".to_string()),
                        style: Some(StyleFile {
                            fg: Some("white".to_string()),
                            bg: None,
                            modifiers: None,
                        }),
                        default: None,
                    })),
                    style: Some(StyleFile {
                        fg: Some("white".to_string()),
                        bg: None,
                        modifiers: None,
                    }),
                },
                label: None,
                label_prop: Some(PropertyFile {
                    kind: PropertyKindFileOrText::Text("Album".to_string()),
                    default: None,
                    style: None,
                }),
                width_percent: None,
                width: Some("30%".to_string()),
                alignment: None,
                scroll_speed: None,
            },
            SongTableColumnFile {
                prop: PropertyFile {
                    kind: PropertyKindFileOrText::Property(SongPropertyFile::Duration),
                    default: Some(Box::new(PropertyFile {
                        kind: PropertyKindFileOrText::Text("-".to_string()),
                        style: None,
                        default: None,
                    })),
                    style: None,
                },
                label: None,
                label_prop: Some(PropertyFile {
                    kind: PropertyKindFileOrText::Text("Duration".to_string()),
                    default: None,
                    style: None,
                }),
                width_percent: None,
                width: Some("15%".to_string()),
                alignment: Some(Alignment::Right),
                scroll_speed: None,
            },
        ])
    }
}

impl TryFrom<QueueTableColumnsFile> for QueueTableColumns {
    type Error = anyhow::Error;

    fn try_from(value: QueueTableColumnsFile) -> Result<Self, Self::Error> {
        Ok(QueueTableColumns(
            value
                .0
                .into_iter()
                .map(|v| -> Result<_> {
                    let prop: Property<SongProperty> = v.prop.convert()?;

                    let text = |label: String| Property {
                        kind: PropertyKindOrText::Text(label),
                        default: None,
                        style: None,
                    };

                    let label = match (v.label, v.label_prop) {
                        (Some(_), Some(new)) | (None, Some(new)) => {
                            new.convert_text_group_only()?
                        }
                        (Some(old), None) => text(old.clone()),
                        (None, None) => match &prop.kind {
                            PropertyKindOrText::Text { .. } => text(String::new()),
                            PropertyKindOrText::Sticker { .. } => text(String::new()),
                            PropertyKindOrText::Transform { .. } => text(String::new()),
                            PropertyKindOrText::Property(prop) => text(prop.to_string()),
                            PropertyKindOrText::Group(_) => text(String::new()),
                        },
                    };

                    Ok(SongTableColumn {
                        prop,
                        label,
                        width: v
                            .width
                            .as_ref()
                            .map_or_else(
                                || -> Result<Option<PercentOrLength>> {
                                    Ok(v.width_percent.map(PercentOrLength::Percent))
                                },
                                |width| -> Result<Option<PercentOrLength>> {
                                    match width.parse() {
                                        Ok(PercentOrLength::Ratio(_)) => {
                                            bail!("song_table_format cannot contain ratio widths.")
                                        }
                                        Ok(val) => Ok(Some(val)),
                                        Err(err) => {
                                            bail!("Invalid width format: '{width}'. Error: {err}")
                                        }
                                    }
                                },
                            )
                            .context("Failed to parse width in song table column width")?
                            .context(
                                "Invalid width config. Song table column width must be specified",
                            )?,
                        alignment: v.alignment.unwrap_or(Alignment::Left),
                        scroll_speed: v.scroll_speed,
                    })
                })
                .try_collect()?,
        ))
    }
}

impl PropertyFile<SongPropertyFile> {
    pub fn convert(self) -> Result<Property<SongProperty>> {
        Ok(Property {
            kind: match self.kind {
                PropertyKindFileOrText::Text(value) => PropertyKindOrText::Text(value),
                PropertyKindFileOrText::Transform(TransformFile::Truncate {
                    content,
                    length,
                    from_start,
                }) => PropertyKindOrText::Transform(Transform::Truncate {
                    content: Box::new((*content).convert()?),
                    length,
                    from_start,
                }),
                PropertyKindFileOrText::Transform(TransformFile::Replace {
                    content,
                    replacements,
                }) => PropertyKindOrText::Transform(Transform::Replace {
                    content: Box::new((*content).convert()?),
                    replacements: {
                        let mut map = std::collections::BTreeMap::new();
                        for replacement in replacements {
                            let replace = replacement.replace.convert()?;
                            if map.insert(replacement.r#match.clone(), replace).is_some() {
                                bail!(
                                    "Duplicate replacement key '{}' in Transform::Replace",
                                    replacement.r#match
                                );
                            }
                        }
                        map
                    },
                }),
                PropertyKindFileOrText::Sticker(value) => PropertyKindOrText::Sticker(value),
                PropertyKindFileOrText::Property(prop) => PropertyKindOrText::Property(prop.into()),
                PropertyKindFileOrText::Group(group) => {
                    let res: Vec<_> = group
                        .into_iter()
                        .map(|p| -> Result<Property<SongProperty>> { p.convert() })
                        .try_collect()?;
                    PropertyKindOrText::Group(res)
                }
            },
            style: self.style.map(|s| s.to_config_or(None, None)).transpose()?,
            default: self
                .default
                .map(|v| -> Result<_> { Ok(Box::new((*v).convert()?)) })
                .transpose()?,
        })
    }

    fn convert_text_group_only(self) -> Result<Property<SongProperty>> {
        Ok(Property {
            kind: match self.kind {
                PropertyKindFileOrText::Transform(_) => {
                    bail!("Transforms are not supported in the label")
                }
                PropertyKindFileOrText::Sticker(_) => {
                    bail!("Stickers are not supported in the label")
                }
                PropertyKindFileOrText::Property(_) => {
                    bail!("Properties are not supported in the label")
                }
                PropertyKindFileOrText::Text(value) => PropertyKindOrText::Text(value),
                PropertyKindFileOrText::Group(group) => {
                    let res: Vec<_> = group
                        .into_iter()
                        .map(|p| -> Result<Property<SongProperty>> { p.convert_text_group_only() })
                        .try_collect()?;
                    PropertyKindOrText::Group(res)
                }
            },
            style: self.style.map(|s| s.to_config_or(None, None)).transpose()?,
            default: self
                .default
                .map(|v| -> Result<_> { Ok(Box::new((*v).convert_text_group_only()?)) })
                .transpose()?,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::config::theme::properties::ReplacementFile;

    fn base_column() -> SongTableColumnFile {
        SongTableColumnFile {
            prop: PropertyFile::property(SongPropertyFile::Title),
            label: None,
            label_prop: None,
            width_percent: None,
            width: Some("10%".to_string()),
            alignment: None,
            scroll_speed: None,
        }
    }

    #[test]
    fn width_prefers_width_over_width_percent() {
        let mut col = base_column();
        col.width = Some("25%".to_string());
        col.width_percent = Some(80);

        let result: QueueTableColumns = QueueTableColumnsFile(vec![col]).try_into().unwrap();
        assert!(matches!(result.0[0].width, PercentOrLength::Percent(25)));
    }

    #[test]
    fn width_uses_width_percent_when_width_is_missing() {
        let mut col = base_column();
        col.width = None;
        col.width_percent = Some(80);

        let result: QueueTableColumns = QueueTableColumnsFile(vec![col]).try_into().unwrap();
        assert!(matches!(result.0[0].width, PercentOrLength::Percent(80)));
    }

    #[test]
    fn width_rejects_ratio_in_song_table() {
        let mut col = base_column();
        col.width = Some("1r".to_string());

        let err = QueueTableColumns::try_from(QueueTableColumnsFile(vec![col])).unwrap_err();
        let err_text = format!("{err:#}");
        assert!(err_text.contains("song_table_format cannot contain ratio widths"));
    }

    #[test]
    fn width_rejects_invalid_format() {
        let mut col = base_column();
        col.width = Some("bad-width".to_string());

        let err = QueueTableColumns::try_from(QueueTableColumnsFile(vec![col])).unwrap_err();
        let err_text = format!("{err:#}");
        assert!(err_text.contains("Invalid width format"));
    }

    #[test]
    fn width_is_required() {
        let mut col = base_column();
        col.width = None;
        col.width_percent = None;

        let err = QueueTableColumns::try_from(QueueTableColumnsFile(vec![col])).unwrap_err();
        assert!(err.to_string().contains("Song table column width must be specified"));
    }

    #[test]
    fn label_prop_rejects_property_kind() {
        let mut col = base_column();
        col.label_prop = Some(PropertyFile::property(SongPropertyFile::Artist));

        let err = QueueTableColumns::try_from(QueueTableColumnsFile(vec![col])).unwrap_err();
        assert!(err.to_string().contains("Properties are not supported in the label"));
    }

    #[test]
    fn prop_style_none_stays_none() {
        let input = PropertyFile {
            kind: PropertyKindFileOrText::Text("x".to_string()),
            style: None,
            default: None,
        };
        let converted = input.convert().unwrap();
        assert!(converted.style.is_none());
    }

    #[test]
    fn label_style_none_stays_none() {
        let input = PropertyFile {
            kind: PropertyKindFileOrText::Text("label".to_string()),
            style: None,
            default: None,
        };
        let converted = input.convert_text_group_only().unwrap();
        assert!(converted.style.is_none());
    }

    #[test]
    fn replace_transform_rejects_duplicate_match_keys() {
        let input = PropertyFile {
            kind: PropertyKindFileOrText::Transform(TransformFile::Replace {
                content: Box::new(PropertyFile::property(SongPropertyFile::Title)),
                replacements: vec![
                    ReplacementFile {
                        r#match: "dup".to_string(),
                        replace: PropertyFile::text("A"),
                    },
                    ReplacementFile {
                        r#match: "dup".to_string(),
                        replace: PropertyFile::text("B"),
                    },
                ],
            }),
            style: None,
            default: None,
        };

        let err = input.convert().unwrap_err();
        assert!(err.to_string().contains("Duplicate replacement key 'dup'"));
    }
}
