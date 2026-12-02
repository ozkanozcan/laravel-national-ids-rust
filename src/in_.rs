//! India: PAN and Aadhaar.

/// Permanent Account Number: `AAAPL1234C`, five letters, four digits and a letter.
///
/// **Format only.** The check letter is not public. The fourth letter is the holder type (`P`
/// person, `C` company, `H` HUF, `F` firm, `A` association, `T` trust, `B` body of individuals,
/// `L` local authority, `J` artificial juridical person, `G` government; the legacy `K` is
/// accepted too). The serial `0000` is rejected.
///
/// Spec: Income Tax Department, "Know your PAN",
/// <https://www.incometax.gov.in/iec/foportal/help/individual/return-applicable-1> and the PAN
/// structure described at <https://en.wikipedia.org/wiki/Permanent_account_number>.
pub mod pan {
    use crate::error::{Error, Result};
    use crate::util::{ensure_len, identifier_api};

    identifier_api!(&['-']);

    /// Validates the PAN format and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, structure or holder type is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[10], "10")?;
        let bytes = compact.as_bytes();

        if !bytes[..5].iter().all(u8::is_ascii_uppercase)
            || !bytes[5..9].iter().all(u8::is_ascii_digit)
            || !bytes[9].is_ascii_uppercase()
        {
            return Err(Error::InvalidFormat("expected five letters, four digits and a letter"));
        }
        if !b"ABCFGHLJPTK".contains(&bytes[3]) {
            return Err(Error::InvalidComponent("holder type"));
        }

        if &compact[5..9] == "0000" {
            return Err(Error::InvalidComponent("serial number"));
        }

        Ok(compact)
    }

    /// The canonical display form (the 10 characters).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        validate(value)
    }
}

/// Aadhaar number: 12 digits, the first one `2` to `9`, with a Verhoeff check digit, written
/// `1234 5678 9012`. Aadhaar numbers encode nothing personal.
///
/// Spec: UIDAI, "Aadhaar Numbering Scheme" (Verhoeff checksum),
/// <https://uidai.gov.in/en/>; Verhoeff, "Error detecting decimal codes", 1969.
pub mod aadhaar {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api, verhoeff_valid};

    identifier_api!(&['-']);

    /// Validates an Aadhaar number and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, first digit or check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[12], "12")?;
        let d = digits(&compact)?;

        if d[0] < 2 {
            return Err(Error::InvalidComponent("first digit"));
        }
        if !verhoeff_valid(&d) {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Formats as `1234 5678 9012`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        Ok(group(&validate(value)?, &[4, 4, 4], " "))
    }
}
