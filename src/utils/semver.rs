//! Semantic Versioning utilities.
//!
//! This module provides a `SemVer` struct for representing semantic versions,
//! parsing from strings (with optional prefix), comparison, and incrementing
//! major, minor, or patch levels. It also defines error types for parsing failures.
//!
//! # Types
//! - [`SemVer`]: Represents a semantic version (major.minor.patch) with optional prefix.
//! - [`VersionLevel`]: Enum for specifying which part of the version to increment.
//! - [`SemVerParseError`]: Error type for parsing failures.
//!
//! # Functions
//! - [`SemVer::from_str`]: Parses a version string into a `SemVer`.
//! - [`SemVer::new`]: Constructs a new `SemVer`.
//! - [`increment_version`]: Increments a version string at the specified level.
//! - [`compare_versions`]: Compares two version strings.
//!
//! # Examples
//! ```rust
//! use vapi_controller::utils::semver::{SemVer, VersionLevel, increment_version};
//!
//! let v = SemVer::from_str("v1.2.3").unwrap();
//! assert_eq!(v.major, 1);
//! assert_eq!(v.prefix, Some("v".to_string()));
//!
//! let next = increment_version("v1.2.3", VersionLevel::Minor).unwrap();
//! assert_eq!(next, "1.3.0");
//! ```

use std::{cmp::Ordering, str::FromStr};

/// Represents a semantic version (major.minor.patch) with optional prefix.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub prefix: Option<String>,
}

impl SemVer {
    /// Constructs a new `SemVer` instance.
    pub fn new(major: u64, minor: u64, patch: u64, prefix: Option<String>) -> Self {
        SemVer {
            major,
            minor,
            patch,
            prefix,
        }
    }
}

/// Specifies which part of the version to increment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionLevel {
    Major,
    Minor,
    Patch,
}

/// Increments a version string at the specified level.
///
/// # Arguments
/// - `version`: The version string to increment.
/// - `level`: The part of the version to increment.
///
/// # Returns
/// - `Ok(String)`: The incremented version string.
/// - `Err(SemVerParseError)`: If parsing fails.
pub fn increment_version(version: &str, level: VersionLevel) -> Result<String, SemVerParseError> {
    let mut semver = SemVer::from_str(version)?;

    match level {
        VersionLevel::Major => {
            semver.major += 1;
            semver.minor = 0;
            semver.patch = 0;
        }
        VersionLevel::Minor => {
            semver.minor += 1;
            semver.patch = 0;
        }
        VersionLevel::Patch => {
            semver.patch += 1;
        }
    }

    Ok(semver.to_string())
}

/// Error type for semantic version parsing failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SemVerParseError {
    NoDigitsFound,
    InvalidFormat,
    ParseIntError,
}

impl std::fmt::Display for SemVerParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SemVerParseError::NoDigitsFound => write!(f, "No digits found in version string"),
            SemVerParseError::InvalidFormat => write!(f, "Invalid version format"),
            SemVerParseError::ParseIntError => write!(f, "Failed to parse integer"),
        }
    }
}

impl std::error::Error for SemVerParseError {}

impl FromStr for SemVer {
    type Err = SemVerParseError;

    /// Parses a version string into a `SemVer`.
    ///
    /// Accepts an optional prefix before the first digit.
    /// Example valid inputs: `"v1.2.3"`, `"1.2.3"`
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Check for the first number from the left and move that to prefix
        let (s, prefix) = if let Some(pos) = s.find(|c: char| c.is_digit(10)) {
            let (pre, num) = s.split_at(pos);
            if pre.is_empty() {
                (s.to_string(), None)
            } else {
                (num.to_string(), Some(pre.to_string()))
            }
        } else {
            return Err(SemVerParseError::NoDigitsFound);
        };

        // Split the version string into components
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() != 3 {
            return Err(SemVerParseError::InvalidFormat);
        }

        let major = parts[0]
            .parse::<u64>()
            .map_err(|_| SemVerParseError::ParseIntError)?;
        let minor = parts[1]
            .parse::<u64>()
            .map_err(|_| SemVerParseError::ParseIntError)?;
        let patch = parts[2]
            .parse::<u64>()
            .map_err(|_| SemVerParseError::ParseIntError)?;

        Ok(SemVer {
            major,
            minor,
            patch,
            prefix,
        })
    }
}

impl std::fmt::Display for SemVer {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Compares two version strings.
///
/// # Errors
/// Returns Parse error if either version string is invalid.
pub fn compare_versions(v1: &str, v2: &str) -> Result<Ordering, SemVerParseError> {
    let semver1 = if let Ok(semver) = SemVer::from_str(v1) {
        semver
    } else {
        return Err(SemVerParseError::InvalidFormat);
    };
    let semver2 = if let Ok(semver) = SemVer::from_str(v2) {
        semver
    } else {
        return Err(SemVerParseError::InvalidFormat);
    };

    Ok(semver1.cmp(&semver2))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_semver_from_str_with_prefix() {
        let v = SemVer::from_str("v1.2.3").unwrap();
        assert_eq!(v.major, 1);
        assert_eq!(v.minor, 2);
        assert_eq!(v.patch, 3);
        assert_eq!(v.prefix, Some("v".to_string()));
    }

    #[test]
    fn test_semver_from_str_no_prefix() {
        let v = SemVer::from_str("1.2.3").unwrap();
        assert_eq!(v.major, 1);
        assert_eq!(v.minor, 2);
        assert_eq!(v.patch, 3);
        assert_eq!(v.prefix, None);
    }

    #[test]
    fn test_semver_from_str_invalid_format() {
        assert_eq!(
            SemVer::from_str("1.2"),
            Err(SemVerParseError::InvalidFormat)
        );
        assert_eq!(
            SemVer::from_str("1.2.3.4"),
            Err(SemVerParseError::InvalidFormat)
        );
        assert_eq!(
            SemVer::from_str("abc"),
            Err(SemVerParseError::NoDigitsFound)
        );
        assert_eq!(
            SemVer::from_str("v1.x.3"),
            Err(SemVerParseError::ParseIntError)
        );
    }

    #[test]
    fn test_semver_display() {
        let v = SemVer::new(1, 2, 3, Some("v".to_string()));
        assert_eq!(format!("{}", v), "1.2.3");
    }

    #[test]
    fn test_compare_versions() {
        assert_eq!(
            compare_versions("1.2.3", "1.2.3"),
            Ok(std::cmp::Ordering::Equal)
        );
        assert_eq!(
            compare_versions("1.2.4", "1.2.3"),
            Ok(std::cmp::Ordering::Greater)
        );
        assert_eq!(
            compare_versions("1.2.2", "1.2.3"),
            Ok(std::cmp::Ordering::Less)
        );
        assert_eq!(
            compare_versions("2.0.0", "1.9.9"),
            Ok(std::cmp::Ordering::Greater)
        );
        assert_eq!(
            compare_versions("0.9.9", "1.0.0"),
            Ok(std::cmp::Ordering::Less)
        );
    }

    #[test]
    fn test_increment_version_major() {
        let v = increment_version("v1.2.3", VersionLevel::Major).unwrap();
        assert_eq!(v, "2.0.0");
    }

    #[test]
    fn test_increment_version_minor() {
        let v = increment_version("v1.2.3", VersionLevel::Minor).unwrap();
        assert_eq!(v, "1.3.0");
    }

    #[test]
    fn test_increment_version_patch() {
        let v = increment_version("v1.2.3", VersionLevel::Patch).unwrap();
        assert_eq!(v, "1.2.4");
    }

    #[test]
    fn test_increment_version_invalid() {
        let err = increment_version("abc", VersionLevel::Patch).unwrap_err();
        assert_eq!(err, SemVerParseError::NoDigitsFound);
    }
}
