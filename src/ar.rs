//! Argentina: CUIT.

/// CUIT (Clave Única de Identificación Tributaria; CUIL has the same structure): 11 digits written
/// `20-12345678-6`. The first two digits are the type (`20 23 24 27` individuals, `30 33 34`
/// companies, `50 51 55` foreign entities), then 8 digits and a modulo 11 check digit: weights `5 4 3 2 7 6 5 4 3 2` and
/// `11 - sum mod 11` (11 is 0 and 10 is 9).
///
/// Spec: AFIP, "Clave Única de Identificación Tributaria",
/// <https://www.afip.gob.ar/> and the algorithm in the AFIP web services developer manual.
pub mod cuit {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api, weighted_sum};

    identifier_api!(&['-']);

    /// Validates a CUIT and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, type prefix or check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[11], "11")?;
        let d = digits(&compact)?;

        if !matches!(d[0] * 10 + d[1], 20 | 23 | 24 | 27 | 30 | 33 | 34 | 50 | 51 | 55) {
            return Err(Error::InvalidComponent("type prefix"));
        }

        let check = match 11 - weighted_sum(&d[..10], &[5, 4, 3, 2, 7, 6, 5, 4, 3, 2]) % 11 {
            11 => 0,
            10 => 9,
            other => other,
        };

        if check != d[10] {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Formats as `20-12345678-6`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        Ok(group(&validate(value)?, &[2, 8, 1], "-"))
    }
}
