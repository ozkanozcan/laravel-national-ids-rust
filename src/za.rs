//! South Africa: ID number.

/// South African ID number: 13 digits `YYMMDD SSSS C A Z`: birth date (two year digits), a gender
/// sequence (`0000` to `4999` women, `5000` to `9999` men), citizenship (`0` citizen, `1`
/// permanent resident), a legacy digit `A` and a Luhn check digit.
///
/// Encoded data: birth date (no century) and sex. See [`parse`].
///
/// Spec: Department of Home Affairs, ID number structure as documented by the South African
/// Revenue Service for validation, <https://www.sars.gov.za/>; the check digit is the standard Luhn
/// algorithm.
pub mod id_number {
    use crate::error::{Error, Result};
    use crate::info::{Info, Sex};
    use crate::util::{digits, ensure_len, identifier_api, luhn_valid, partial_date, two};

    identifier_api!(&['-']);

    /// Validates an ID number and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, date, citizenship digit or check digit
    /// is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[13], "13")?;
        let d = digits(&compact)?;

        partial_date(two(&d[0..2]), two(&d[2..4]), two(&d[4..6]))?;

        if d[10] > 1 {
            return Err(Error::InvalidComponent("citizenship digit"));
        }
        if !luhn_valid(&d) {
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
            birth_date: Some(partial_date(two(&d[0..2]), two(&d[2..4]), two(&d[4..6]))?),
            sex: Some(if d[6] >= 5 { Sex::Male } else { Sex::Female }),
            place: None,
        })
    }

    /// The canonical display form (the plain 13 digits).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        validate(value)
    }
}
