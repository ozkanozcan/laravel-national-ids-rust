//! The typed error explaining why an identifier was rejected.
//!
//! Errors never contain the identifier itself, only lengths and fixed descriptions, so they are safe
//! to log.

/// Why a value is not a valid identifier.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The value is empty (or only separators and whitespace).
    #[error("the value is empty")]
    Empty,
    /// The value has the wrong number of characters.
    #[error("wrong length: {found} characters, expected {expected}")]
    InvalidLength {
        /// Number of characters found after normalization.
        found: usize,
        /// Human readable expectation, such as `"11"` or `"10 or 12"`.
        expected: &'static str,
    },
    /// The value contains characters that are not allowed at their position.
    #[error("contains characters that are not allowed")]
    InvalidCharacters,
    /// The overall structure is wrong (prefix, letter positions, repeated digits and so on).
    #[error("invalid format: {0}")]
    InvalidFormat(&'static str),
    /// A component such as an area number, prefix or sequence is outside its allowed range.
    #[error("invalid component: {0}")]
    InvalidComponent(&'static str),
    /// The encoded date does not exist.
    #[error("the encoded date is not a real date")]
    InvalidDate,
    /// The check digit or check character does not match.
    #[error("the check digit does not match")]
    InvalidChecksum,
}

impl Error {
    /// A stable machine readable code, handy for translations and API responses.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::InvalidLength { .. } => "length",
            Self::InvalidCharacters => "characters",
            Self::InvalidFormat(_) => "format",
            Self::InvalidComponent(_) => "component",
            Self::InvalidDate => "date",
            Self::InvalidChecksum => "checksum",
        }
    }
}

/// Result alias used by the whole crate.
pub type Result<T> = std::result::Result<T, Error>;
