//! Canada: SIN.

/// Social Insurance Number: 9 digits with a Luhn check digit, written `123 456 782`. The first
/// digit is a region code (`1` to `7`, `9` for temporary residents); `0` and `8` are not used.
///
/// Spec: Employment and Social Development Canada, "Social Insurance Number",
/// <https://www.canada.ca/en/employment-social-development/services/sin.html>; the Luhn check is
/// described in the Canada Revenue Agency's payroll validation notes.
pub mod sin {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api, luhn_valid};

    identifier_api!(&['-']);

    /// Validates a SIN and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, first digit or check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[9], "9")?;
        let d = digits(&compact)?;

        if matches!(d[0], 0 | 8) {
            return Err(Error::InvalidComponent("first digit"));
        }
        if !luhn_valid(&d) {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Formats as `123 456 782`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        Ok(group(&validate(value)?, &[3, 3, 3], " "))
    }
}
