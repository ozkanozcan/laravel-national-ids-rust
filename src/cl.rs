//! Chile: RUT.

/// RUT (Rol Único Tributario), also the RUN of persons: a 7 or 8 digit body and a check character
/// (`0` to `9` or `K`), written `12.345.678-5`.
///
/// The body digits are multiplied from the right by `2 3 4 5 6 7 2 3 ...`; the check is
/// `11 - sum mod 11` with 11 as `0` and 10 as `K`.
///
/// Spec: Servicio de Impuestos Internos, "Rol Único Tributario",
/// <https://www.sii.cl/> (the modulo 11 rule is the one published for RUT validation).
pub mod rut {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, identifier_api};

    identifier_api!(&['.', '-']);

    /// Validates a RUT (a leading `CL` prefix is accepted) and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters or check character is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let mut compact = compact(value);
        if let Some(rest) = compact.strip_prefix("CL") {
            compact = rest.to_owned();
        }
        ensure_len(&compact, &[8, 9], "8 or 9")?;
        let (body, check) = compact.split_at(compact.len() - 1);
        let d = digits(body)?;

        if d.iter().all(|digit| *digit == 0) {
            return Err(Error::InvalidFormat("the body is zero"));
        }

        let sum: u32 = d
            .iter()
            .rev()
            .enumerate()
            .map(|(i, digit)| digit * (2 + (i as u32 % 6)))
            .sum();
        let expected = match 11 - sum % 11 {
            11 => '0',
            10 => 'K',
            digit => char::from_digit(digit, 10).ok_or(Error::InvalidCharacters)?,
        };

        if !check.chars().all(|c| c.is_ascii_digit() || c == 'K') {
            return Err(Error::InvalidCharacters);
        }
        if !check.starts_with(expected) {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Formats as `12.345.678-5`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        let compact = validate(value)?;
        let (body, check) = compact.split_at(compact.len() - 1);
        let mut grouped = String::new();

        for (index, c) in body.chars().enumerate() {
            if index > 0 && (body.len() - index) % 3 == 0 {
                grouped.push('.');
            }
            grouped.push(c);
        }

        Ok(format!("{grouped}-{check}"))
    }
}
