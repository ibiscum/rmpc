use std::{fmt::Display, str::FromStr};

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Eq, PartialEq, Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Version {
    pub major: u8,
    pub minor: u8,
    pub patch: u8,
}

impl Version {
    pub fn new(major: u8, minor: u8, patch: u8) -> Self {
        Self { major, minor, patch }
    }
}

impl Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[derive(Error, Debug)]
pub enum VersionParseError {
    #[error("Invalid format, {0}")]
    InvalidFormat(String),
    #[error("Failed to parse version number, {0}")]
    Parse(#[from] std::num::ParseIntError),
}

impl FromStr for Version {
    type Err = VersionParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_component(value: &str, name: &str, input: &str) -> Result<u8, VersionParseError> {
            if value.is_empty() {
                return Err(VersionParseError::InvalidFormat(format!(
                    "Cannot parse {name} version from '{input}'"
                )));
            }

            Ok(value.parse()?)
        }

        let trimmed = s.trim();
        let core = trimmed
            .split_once(['-', '+'])
            .map_or(trimmed, |(core, _suffix)| core);
        let mut parts = core.split('.');
        let major = parts.next().ok_or(VersionParseError::InvalidFormat(format!(
            "Cannot parse major version from '{s}'"
        )))?;
        let minor = parts.next().ok_or(VersionParseError::InvalidFormat(format!(
            "Cannot parse minor version from '{s}'"
        )))?;
        let patch = parts.next().ok_or(VersionParseError::InvalidFormat(format!(
            "Cannot parse patch version from '{s}'"
        )))?;

        if parts.next().is_some() {
            return Err(VersionParseError::InvalidFormat(format!(
                "Expected 'major.minor.patch' format, got '{s}'"
            )));
        }

        Ok(Self {
            major: parse_component(major, "major", s)?,
            minor: parse_component(minor, "minor", s)?,
            patch: parse_component(patch, "patch", s)?,
        })
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.major
            .cmp(&other.major)
            .then(self.minor.cmp(&other.minor))
            .then(self.patch.cmp(&other.patch))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use crate::version::{Version, VersionParseError};

    #[test]
    fn test_version_eq() {
        let version_1: Version = "0.22.0".parse().unwrap();
        let version_2: Version = "0.22.0".parse().unwrap();

        assert_eq!(version_1, version_2);
    }

    #[test]
    fn test_version_major() {
        let version_1: Version = "1.23.0".parse().unwrap();
        let version_2: Version = "0.28.0".parse().unwrap();

        assert!(version_1 > version_2);
    }

    #[test]
    fn test_version_minor() {
        let version_1: Version = "0.23.0".parse().unwrap();
        let version_2: Version = "0.22.0".parse().unwrap();

        assert!(version_1 > version_2);
    }

    #[test]
    fn test_version_patch() {
        let version_1: Version = "0.22.1".parse().unwrap();
        let version_2: Version = "0.22.0".parse().unwrap();

        assert!(version_1 > version_2);
    }

    #[test]
    fn test_version_parse_trims_input() {
        let version: Version = " 1.2.3 ".parse().unwrap();
        assert_eq!(version, Version::new(1, 2, 3));
    }

    #[test]
    fn test_version_parse_rejects_too_many_parts() {
        let err = "1.2.3.4".parse::<Version>().unwrap_err();
        assert!(matches!(err, VersionParseError::InvalidFormat(_)));
    }

    #[test]
    fn test_version_parse_rejects_too_few_parts() {
        let err = "1.2".parse::<Version>().unwrap_err();
        assert!(matches!(err, VersionParseError::InvalidFormat(_)));
    }

    #[test]
    fn test_version_parse_rejects_non_numeric_values() {
        let err = "1.x.3".parse::<Version>().unwrap_err();
        assert!(matches!(err, VersionParseError::Parse(_)));
    }

    #[test]
    fn test_version_parse_rejects_empty_components_as_invalid_format() {
        for input in [".1.2", "1..2", "1.2."] {
            let err = input.parse::<Version>().unwrap_err();
            assert!(matches!(err, VersionParseError::InvalidFormat(_)));
        }
    }

    #[test]
    fn test_version_parse_rejects_out_of_range_values() {
        let err = "256.0.0".parse::<Version>().unwrap_err();
        assert!(matches!(err, VersionParseError::Parse(_)));
    }

    #[test]
    fn test_version_display_roundtrip() {
        let version: Version = "12.34.56".parse().unwrap();
        assert_eq!(version.to_string(), "12.34.56");
    }

    #[test]
    fn test_version_parse_accepts_semver_prerelease_for_forks() {
        let version: Version = "1.2.3-ibiscum.1".parse().unwrap();
        assert_eq!(version, Version::new(1, 2, 3));
    }

    #[test]
    fn test_version_parse_accepts_semver_build_metadata() {
        let version: Version = "1.2.3+build.7".parse().unwrap();
        assert_eq!(version, Version::new(1, 2, 3));
    }

    #[test]
    fn test_version_parse_accepts_semver_prerelease_and_build_metadata() {
        let version: Version = "1.2.3-ibiscum.1+build.7".parse().unwrap();
        assert_eq!(version, Version::new(1, 2, 3));
    }
}
