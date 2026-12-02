//! Poland: PESEL and NIP.

/// PESEL: 11 digits `YYMMDDZZZXQ`. The month carries the century (`+80` for 1800s, `+0` 1900s,
/// `+20` 2000s, `+40` 2100s, `+60` 2200s), the digit before the last is odd for men and even for
/// women, and the last digit is `(10 - (weighted sum with 1,3,7,9,1,3,7,9,1,3) mod 10) mod 10`.
///
/// Encoded data: full birth date and sex. See [`parse`].
///
/// Spec: Ministerstwo Cyfryzacji, Rozporządzenie w sprawie numeru PESEL,
/// <https://www.gov.pl/web/cyfryzacja/czym-jest-numer-pesel>.
pub mod pesel {
    use crate::error::{Error, Result};
    use crate::info::Info;
    use crate::util::{digits, ensure_len, full_date, identifier_api, sex_from_odd, two, weighted_sum};

    identifier_api!(&['-', '.']);

    fn date(d: &[u32]) -> Result<crate::info::BirthDate> {
        let year_in_century = u16::from(two(&d[0..2]));
        let raw_month = two(&d[2..4]);
        let (century, month) = match raw_month {
            1..=12 => (1900, raw_month),
            21..=32 => (2000, raw_month - 20),
            41..=52 => (2100, raw_month - 40),
            61..=72 => (2200, raw_month - 60),
            81..=92 => (1800, raw_month - 80),
            _ => return Err(Error::InvalidDate),
        };

        full_date(century + year_in_century, month, two(&d[4..6]))
    }

    /// Validates a PESEL and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, date or check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[11], "11")?;
        let d = digits(&compact)?;

        date(&d)?;

        let sum = weighted_sum(&d[..10], &[1, 3, 7, 9, 1, 3, 7, 9, 1, 3]);
        if (10 - sum % 10) % 10 != d[10] {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Decodes the birth date and the sex.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn parse(value: &str) -> Result<Info> {
        let compact = validate(value)?;
        let d = digits(&compact)?;

        Ok(Info {
            birth_date: Some(date(&d)?),
            sex: Some(sex_from_odd(true, d[9])),
            place: None,
        })
    }

    /// The canonical display form (the plain 11 digits).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        validate(value)
    }
}

/// NIP (Numer Identyfikacji Podatkowej): 10 digits, the last is `(6a + 5b + 7c + 2d + 3e + 4f + 5g +
/// 6h + 7i) mod 11` (a remainder of 10 is never valid). Written `123-456-32-18`. A leading `PL` is
/// accepted.
///
/// Spec: Ustawa o zasadach ewidencji i identyfikacji podatników, art. 4 and the Ministerstwo
/// Finansów algorithm, <https://www.podatki.gov.pl/>.
pub mod nip {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, identifier_api, weighted_sum};

    identifier_api!(&['-', '.']);

    /// Validates a NIP and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters or check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let mut compact = compact(value);
        if let Some(rest) = compact.strip_prefix("PL") {
            compact = rest.to_owned();
        }
        ensure_len(&compact, &[10], "10")?;
        let d = digits(&compact)?;
        let sum = weighted_sum(&d[..9], &[6, 5, 7, 2, 3, 4, 5, 6, 7]);

        if sum % 11 != d[9] {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Formats as `123-456-32-18`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        Ok(crate::util::group(&validate(value)?, &[3, 3, 2, 2], "-"))
    }
}
