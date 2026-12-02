//! Denmark: CPR number.

/// CPR number (Det Centrale Personregister): `DDMMYY-SSSS`, 10 digits.
///
/// **Format only, no checksum, on purpose.** The old modulo 11 check digit is no longer enforced:
/// since 1 October 2007 the CPR office issues numbers that fail the modulo 11 rule because the
/// supply of valid ones ran out, so a checksum would reject real people. This module checks the
/// length, the real calendar date and the sequence structure. [`modulus11_matches`] is available
/// for information (for example to spot typos) but is not part of [`validate`].
///
/// Encoded data: birth date, with the century derived from the first sequence digit and the two
/// year digits, and sex (the last digit is odd for men, even for women). See [`parse`].
///
/// Spec: Økonomistyrelsen / CPR-kontoret, "Personnumre",
/// <https://www.cpr.dk/cpr-systemet/personnumre-uden-kontrolciffer-modulus-11-kontrol/>.
pub mod cpr {
    use crate::error::Result;
    use crate::info::Info;
    use crate::util::{digits, ensure_len, full_date, identifier_api, sex_from_odd, two, weighted_sum};

    identifier_api!(&['-']);

    fn century(sequence_first: u32, year_in_century: u8) -> u16 {
        match (sequence_first, year_in_century) {
            (0..=3, _) => 1900,
            (4 | 9, 0..=36) => 2000,
            (4 | 9, _) => 1900,
            (_, 0..=57) => 2000,
            _ => 1800,
        }
    }

    fn date(d: &[u32]) -> Result<crate::info::BirthDate> {
        let year_in_century = two(&d[4..6]);
        let year = century(d[6], year_in_century) + u16::from(year_in_century);

        full_date(year, two(&d[2..4]), two(&d[0..2]))
    }

    /// Validates the CPR structure (not a checksum) and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters or the date is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[10], "10")?;
        let d = digits(&compact)?;

        date(&d)?;

        Ok(compact)
    }

    /// Whether the number also satisfies the historic modulo 11 rule (weights 4,3,2,7,6,5,4,3,2,1).
    #[must_use]
    pub fn modulus11_matches(value: &str) -> bool {
        let Ok(compact) = validate(value) else {
            return false;
        };

        digits(&compact).is_ok_and(|d| weighted_sum(&d, &[4, 3, 2, 7, 6, 5, 4, 3, 2, 1]).is_multiple_of(11))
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

    /// Formats as `DDMMYY-SSSS`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        let compact = validate(value)?;

        Ok(format!("{}-{}", &compact[..6], &compact[6..]))
    }
}
