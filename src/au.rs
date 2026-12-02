//! Australia: TFN and ABN.

/// Tax File Number: 9 digits (legacy 8 digit numbers are accepted), weighted modulo 11 check.
///
/// The weighted sum with `1 4 3 7 5 8 6 9 10` (9 digits) or `10 7 8 4 6 3 5 1` (8 digits) must be a
/// multiple of 11.
///
/// Spec: Australian Taxation Office, "TFN algorithm" for software developers,
/// <https://www.ato.gov.au/> (the published validation rules for TFN).
pub mod tfn {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api, weighted_sum};

    identifier_api!(&['-']);

    /// Validates a TFN and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters or the checksum is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[8, 9], "8 or 9")?;
        let d = digits(&compact)?;
        let weights: &[u32] = if d.len() == 9 {
            &[1, 4, 3, 7, 5, 8, 6, 9, 10]
        } else {
            &[10, 7, 8, 4, 6, 3, 5, 1]
        };
        let sum = weighted_sum(&d, weights);

        if sum == 0 {
            return Err(Error::InvalidFormat("all digits are zero"));
        }
        if !sum.is_multiple_of(11) {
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
        let compact = validate(value)?;
        let sizes: &[usize] = if compact.len() == 9 { &[3, 3, 3] } else { &[3, 3, 2] };

        Ok(group(&compact, sizes, " "))
    }
}

/// Australian Business Number: 11 digits, written `12 345 678 901`.
///
/// Subtract 1 from the first digit, multiply the digits by `10 1 3 5 7 9 11 13 15 17 19`; the sum
/// must be a multiple of 89.
///
/// Spec: Australian Business Register, "ABN format",
/// <https://abr.business.gov.au/Help/AbnFormat>.
pub mod abn {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api, weighted_sum};

    identifier_api!(&['-']);

    /// Validates an ABN (a leading `AU` prefix is accepted) and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, first digit or checksum is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let mut compact = compact(value);
        if let Some(rest) = compact.strip_prefix("AU") {
            compact = rest.to_owned();
        }
        ensure_len(&compact, &[11], "11")?;
        let mut d = digits(&compact)?;

        if d[0] == 0 {
            return Err(Error::InvalidComponent("first digit"));
        }
        d[0] -= 1;

        if !weighted_sum(&d, &[10, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19]).is_multiple_of(89) {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Formats as `12 345 678 901`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        Ok(group(&validate(value)?, &[2, 3, 3, 3], " "))
    }
}
