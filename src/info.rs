//! Data encoded inside some identifiers (birth date, sex, place code).
//!
//! # Privacy
//!
//! A birth date or a place code derived from an identifier is personal data. These types therefore
//! implement `Debug` without printing the data, so an accidental `{:?}` or `tracing` field does not
//! leak it. Read the values through the accessors only where you really need them, and do not log
//! them. Identifiers such as the Turkish TC Kimlik No or the German Steuer-IdNr do not encode
//! anything, so [`Info`] is empty for them.

use std::fmt;

/// The sex encoded in an identifier, where the identifier has one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sex {
    /// Female.
    Female,
    /// Male.
    Male,
}

/// A birth date decoded from an identifier.
///
/// Many identifiers store only two year digits. [`year`](Self::year) is `Some` only when the
/// century can be determined from the identifier itself (for example a Polish PESEL, a Finnish
/// henkilötunnus or a 12 digit Swedish personnummer). Otherwise use
/// [`year_in_century`](Self::year_in_century).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct BirthDate {
    pub(crate) year: Option<u16>,
    pub(crate) year_in_century: u8,
    pub(crate) month: u8,
    pub(crate) day: Option<u8>,
}

impl BirthDate {
    /// The full year, when the identifier determines the century.
    #[must_use]
    pub const fn year(&self) -> Option<u16> {
        self.year
    }

    /// The last two digits of the year (0 to 99).
    #[must_use]
    pub const fn year_in_century(&self) -> u8 {
        self.year_in_century
    }

    /// The month (1 to 12).
    #[must_use]
    pub const fn month(&self) -> u8 {
        self.month
    }

    /// The day of the month (1 to 31), or `None` when the identifier carries no day (French NIR).
    #[must_use]
    pub const fn day(&self) -> Option<u8> {
        self.day
    }
}

impl fmt::Debug for BirthDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BirthDate(<masked>)")
    }
}

/// Personal data decoded from a valid identifier. Every field is `None` when the identifier does
/// not encode it. `Debug` never prints the values.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Info {
    pub(crate) birth_date: Option<BirthDate>,
    pub(crate) sex: Option<Sex>,
    pub(crate) place: Option<String>,
}

impl Info {
    /// The encoded birth date.
    #[must_use]
    pub const fn birth_date(&self) -> Option<BirthDate> {
        self.birth_date
    }

    /// The encoded sex.
    #[must_use]
    pub const fn sex(&self) -> Option<Sex> {
        self.sex
    }

    /// A place code: the Belfiore code of a Codice Fiscale, the state code of a CURP or the
    /// department of a French NIR. These are codes, not names.
    #[must_use]
    pub fn place(&self) -> Option<&str> {
        self.place.as_deref()
    }

    /// Whether the identifier encodes nothing.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.birth_date.is_none() && self.sex.is_none() && self.place.is_none()
    }
}

impl fmt::Debug for Info {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Info")
            .field("birth_date", &self.birth_date.map(|_| "<masked>"))
            .field("sex", &self.sex.map(|_| "<masked>"))
            .field("place", &self.place.as_ref().map(|_| "<masked>"))
            .finish()
    }
}
