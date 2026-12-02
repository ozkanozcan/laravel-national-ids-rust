//! Germany: Steuerliche Identifikationsnummer.

/// Steuerliche Identifikationsnummer (Steuer-IdNr, tax ID of natural persons): 11 digits, the last
/// is an ISO 7064 mod 11,10 check digit over the first ten.
///
/// Further rules: the number does not start with 0; among the first ten digits exactly one digit
/// occurs two or three times and all others at most once (so one or two digits are missing); a
/// digit that occurs three times must not occur three times in a row. The number encodes no
/// personal data.
///
/// Spec: Bundeszentralamt für Steuern, "Aufbau der Steuer-ID" and the algorithm description
/// <https://www.bzst.de/DE/Privatpersonen/SteuerlicheIdentifikationsnummer/steuerlicheidentifikationsnummer_node.html>
/// (the check digit procedure follows ISO 7064, `11,10`).
pub mod steuer_id {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api, iso7064_mod_11_10};

    identifier_api!(&['-', '.', '/']);

    /// Validates a Steuer-IdNr and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, digit pattern or check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[11], "11")?;
        let d = digits(&compact)?;

        if d[0] == 0 {
            return Err(Error::InvalidFormat("must not start with 0"));
        }

        let mut counts = [0_u8; 10];
        for digit in &d[..10] {
            counts[*digit as usize] += 1;
        }
        let repeated = counts.iter().filter(|count| **count >= 2).count();
        if repeated != 1 || counts.iter().any(|count| *count > 3) {
            return Err(Error::InvalidFormat("unexpected digit repetition"));
        }
        if d[..10].windows(3).any(|w| w[0] == w[1] && w[1] == w[2]) {
            return Err(Error::InvalidFormat("three identical digits in a row"));
        }

        if iso7064_mod_11_10(&d[..10]) != d[10] {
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
