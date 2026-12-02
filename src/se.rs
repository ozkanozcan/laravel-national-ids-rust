//! Sweden: personnummer.

/// Personnummer: `YYMMDD-NNNC` (10 digits) or `YYYYMMDD-NNNC` (12 digits). The last digit is a Luhn
/// check digit over the ten digit form. A `+` instead of `-` marks people aged 100 or more. Day
/// numbers 61 to 91 mark coordination numbers (samordningsnummer, day plus 60).
///
/// Encoded data: birth date (full year only for the 12 digit form, since 10 digits carry no
/// century) and, for regular numbers, sex (ninth digit odd for men, even for women). See [`parse`].
///
/// Spec: Skatteverket, "Personnummer" and "Samordningsnummer",
/// <https://www.skatteverket.se/privat/folkbokforing/personnummer.4.3810a01c150939e893f18c29.html>.
pub mod personnummer {
    use crate::error::{Error, Result};
    use crate::info::{BirthDate, Info};
    use crate::util::{digits, ensure_len, full_date, identifier_api, luhn_valid, partial_date, sex_from_odd, two};

    identifier_api!(&['-', '+']);

    /// Returns (date, coordination number flag) for a compact value.
    fn date(d: &[u32]) -> Result<(BirthDate, bool)> {
        let offset = if d.len() == 12 { 2 } else { 0 };
        let month = two(&d[offset + 2..offset + 4]);
        let mut day = two(&d[offset + 4..offset + 6]);
        let coordination = day > 60;
        if coordination {
            day -= 60;
        }
        let year_in_century = two(&d[offset..offset + 2]);

        let date = if d.len() == 12 {
            let century = u16::from(two(&d[0..2]));
            full_date(century * 100 + u16::from(year_in_century), month, day)?
        } else {
            partial_date(year_in_century, month, day)?
        };

        Ok((date, coordination))
    }

    /// Validates a personnummer and returns its compact form (10 or 12 digits).
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, date or check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[10, 12], "10 or 12")?;
        let d = digits(&compact)?;

        date(&d)?;

        if !luhn_valid(&d[d.len() - 10..]) {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Decodes the birth date and, for regular numbers, the sex.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn parse(value: &str) -> Result<Info> {
        let compact = validate(value)?;
        let d = digits(&compact)?;
        let (birth_date, coordination) = date(&d)?;
        let sex = (!coordination).then(|| sex_from_odd(true, d[d.len() - 2]));

        Ok(Info {
            birth_date: Some(birth_date),
            sex,
            place: None,
        })
    }

    /// Formats as `YYMMDD-NNNC` or `YYYYMMDD-NNNC`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        let compact = validate(value)?;
        let split = compact.len() - 4;

        Ok(format!("{}-{}", &compact[..split], &compact[split..]))
    }
}
