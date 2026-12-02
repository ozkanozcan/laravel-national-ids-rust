//! Norway: fødselsnummer.

/// Fødselsnummer: `DDMMYYIIICC`, 11 digits with two modulo 11 check digits.
///
/// `k1 = 11 - (3d1 + 7d2 + 6d3 + d4 + 8d5 + 9d6 + 4d7 + 5d8 + 2d9) mod 11` and
/// `k2 = 11 - (5d1 + 4d2 + 3d3 + 2d4 + 7d5 + 6d6 + 5d7 + 4d8 + 3d9 + 2k1) mod 11`, where a result of
/// 11 becomes 0 and a result of 10 is never valid.
///
/// Variants handled: D-numbers (day plus 40), H-numbers (month plus 40) and FH-numbers (first digit
/// 8 or 9, no birth date). Synthetic test numbers (month plus 80) are rejected.
///
/// Encoded data: birth date (century from the individual number `III`) and sex (ninth digit odd
/// for men, even for women). See [`parse`]. FH-numbers encode nothing.
///
/// Spec: Skatteetaten, "Fødselsnummer",
/// <https://www.skatteetaten.no/en/person/foreign/are-you-a-resident-in-norway/national-identity-number/>
/// and the algorithm at <https://no.wikipedia.org/wiki/F%C3%B8dselsnummer>.
pub mod fodselsnummer {
    use crate::error::{Error, Result};
    use crate::info::{BirthDate, Info};
    use crate::util::{digits, ensure_len, full_date, identifier_api, number, sex_from_odd, two, weighted_sum};

    identifier_api!(&['-', '.']);

    fn check(digits: &[u32], weights: &[u32]) -> Option<u32> {
        match 11 - weighted_sum(digits, weights) % 11 {
            11 => Some(0),
            10 => None,
            other => Some(other),
        }
    }

    fn is_fh(d: &[u32]) -> bool {
        matches!(d[0], 8 | 9)
    }

    fn date(d: &[u32]) -> Result<BirthDate> {
        let mut day = two(&d[0..2]);
        let mut month = two(&d[2..4]);
        let yy = u16::from(two(&d[4..6]));
        let individual = number(&d[6..9]);

        if day > 40 {
            day -= 40;
        }
        if month > 40 {
            month -= 40;
        }

        let century = match (individual, yy) {
            (0..=499, _) => 1900,
            (500..=749, 54..=99) => 1800,
            (500..=999, 0..=39) => 2000,
            (900..=999, 40..=99) => 1900,
            _ => return Err(Error::InvalidComponent("individual number does not match the year")),
        };

        full_date(century + yy, month, day)
    }

    /// Validates a fødselsnummer (or D-, H-, FH-number) and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, date or a check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[11], "11")?;
        let d = digits(&compact)?;

        let k1 = check(&d[..9], &[3, 7, 6, 1, 8, 9, 4, 5, 2]).ok_or(Error::InvalidChecksum)?;
        let k2 = check(&d[..10], &[5, 4, 3, 2, 7, 6, 5, 4, 3, 2]).ok_or(Error::InvalidChecksum)?;
        if k1 != d[9] || k2 != d[10] {
            return Err(Error::InvalidChecksum);
        }

        if !is_fh(&d) {
            date(&d)?;
        }

        Ok(compact)
    }

    /// Decodes the birth date and the sex (nothing for FH-numbers).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn parse(value: &str) -> Result<Info> {
        let compact = validate(value)?;
        let d = digits(&compact)?;

        if is_fh(&d) {
            return Ok(Info::default());
        }

        Ok(Info {
            birth_date: Some(date(&d)?),
            sex: Some(sex_from_odd(true, d[8])),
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
