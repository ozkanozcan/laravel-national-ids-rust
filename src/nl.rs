//! Netherlands: BSN.

/// BSN (burgerservicenummer): 9 digits, the "11-proef": `9a + 8b + 7c + 6d + 5e + 4f + 3g + 2h - i`
/// must be a multiple of 11 (and not zero). Eight digit numbers are accepted with an implied
/// leading zero. The number encodes no personal data.
///
/// Spec: Rijksoverheid, <https://www.rvig.nl/bsn> (the 11-proef is the standard check described
/// there and in NEN 5825).
pub mod bsn {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api};

    identifier_api!(&['-', '.']);

    /// Validates a BSN and returns its compact form padded to 9 digits.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters or the 11-proef failed.
    pub fn validate(value: &str) -> Result<String> {
        let mut compact = compact(value);
        ensure_len(&compact, &[8, 9], "8 or 9")?;
        if compact.len() == 8 {
            compact.insert(0, '0');
        }
        let d = digits(&compact)?;
        let weights = [9_i32, 8, 7, 6, 5, 4, 3, 2, -1];
        let sum: i32 = d
            .iter()
            .zip(weights)
            .map(|(digit, weight)| *digit as i32 * weight)
            .sum();

        if d.iter().all(|digit| *digit == 0) {
            return Err(Error::InvalidFormat("all digits are zero"));
        }
        if sum % 11 != 0 {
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
