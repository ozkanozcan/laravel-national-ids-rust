//! United Kingdom: National Insurance number and Unique Taxpayer Reference.

/// National Insurance number (NINO): two prefix letters, six digits and a suffix letter `A` to
/// `D`, written `QQ 12 34 56 C`.
///
/// **Format only.** There is no public check digit. Rules applied (HMRC, "National Insurance
/// numbers"): the letters `D F I Q U V` are never used in the prefix, `O` is not used as the second
/// letter, and the prefixes `BG GB NK KN TN NT ZZ` are not allocated.
///
/// Spec: <https://www.gov.uk/hmrc-internal-manuals/national-insurance-manual/nim39110>.
pub mod nino {
    use crate::error::{Error, Result};
    use crate::util::{ensure_len, group, identifier_api};

    identifier_api!(&['-']);

    const FORBIDDEN_PREFIXES: [&str; 7] = ["BG", "GB", "NK", "KN", "TN", "NT", "ZZ"];

    /// Validates the NINO format and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters or prefix is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[9], "9")?;
        let bytes = compact.as_bytes();

        if !bytes[..2].iter().all(u8::is_ascii_uppercase)
            || !bytes[2..8].iter().all(u8::is_ascii_digit)
            || !matches!(bytes[8], b'A'..=b'D')
        {
            return Err(Error::InvalidFormat(
                "expected two letters, six digits and a letter A to D",
            ));
        }

        let forbidden = b"DFIQUV";
        if forbidden.contains(&bytes[0]) || forbidden.contains(&bytes[1]) || bytes[1] == b'O' {
            return Err(Error::InvalidComponent("prefix letters"));
        }
        if FORBIDDEN_PREFIXES.contains(&&compact[..2]) {
            return Err(Error::InvalidComponent("unallocated prefix"));
        }

        Ok(compact)
    }

    /// Formats as `QQ 12 34 56 C`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        Ok(group(&validate(value)?, &[2, 2, 2, 2, 1], " "))
    }
}

/// Unique Taxpayer Reference (UTR): 10 digits, written `12345 67890`; an optional trailing `K`
/// (used on some forms) is accepted and dropped.
///
/// **Format only.** HMRC does not publish the check digit rule, so only length and characters
/// (and not all zeros) are checked.
///
/// Spec: <https://www.gov.uk/find-lost-utr-number>.
pub mod utr {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api};

    identifier_api!(&['-']);

    /// Validates the UTR format and returns its compact 10 digit form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length or characters are wrong.
    pub fn validate(value: &str) -> Result<String> {
        let mut compact = compact(value);
        if compact.len() == 11 && compact.ends_with('K') {
            compact.pop();
        }
        ensure_len(&compact, &[10], "10")?;
        let d = digits(&compact)?;

        if d.iter().all(|digit| *digit == 0) {
            return Err(Error::InvalidFormat("all digits are zero"));
        }

        Ok(compact)
    }

    /// Whether the number also matches the unofficial check digit (first digit, weights
    /// `6 7 8 9 10 5 4 3 2` over the other nine, check `"21987654321"[sum mod 11]`). HMRC does not
    /// publish this rule, so it is informational and not part of [`validate`].
    #[must_use]
    pub fn checksum_matches(value: &str) -> bool {
        let Ok(compact) = validate(value) else {
            return false;
        };

        digits(&compact).is_ok_and(|d| {
            let sum = crate::util::weighted_sum(&d[1..], &[6, 7, 8, 9, 10, 5, 4, 3, 2]);

            d[0] == u32::from(b"21987654321"[(sum % 11) as usize] - b'0')
        })
    }

    /// Formats as `12345 67890`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        Ok(group(&validate(value)?, &[5, 5], " "))
    }
}
