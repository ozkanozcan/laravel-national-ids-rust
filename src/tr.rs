//! Turkey: TC Kimlik No and Vergi Kimlik No.

/// T.C. Kimlik No (national identity number): 11 digits, never starts with 0, two check digits.
///
/// The 10th digit is `((d1 + d3 + d5 + d7 + d9) * 7 - (d2 + d4 + d6 + d8)) mod 10` and the 11th is
/// the sum of the first ten digits `mod 10`. The number encodes no personal data.
///
/// Spec: the published algorithm of the Nüfus ve Vatandaşlık İşleri Genel Müdürlüğü (NVI) as
/// documented at <https://tr.wikipedia.org/wiki/T.C._kimlik_numarası> and used by the NVI KPS
/// verification service (<https://tckimlik.nvi.gov.tr/>).
pub mod tckn {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, identifier_api};

    identifier_api!(&['-', '.']);

    /// Validates a TC Kimlik No and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, leading zero or a check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[11], "11")?;
        let d = digits(&compact)?;

        if d[0] == 0 {
            return Err(Error::InvalidFormat("must not start with 0"));
        }

        let odd = d[0] + d[2] + d[4] + d[6] + d[8];
        let even = d[1] + d[3] + d[5] + d[7];

        // `- even (mod 10)` is `+ 9 * even (mod 10)` without leaving unsigned arithmetic.
        if (odd * 7 + even * 9) % 10 != d[9] || d[..10].iter().sum::<u32>() % 10 != d[10] {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// The canonical display form (the plain 11 digits).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        validate(value)
    }
}

/// Vergi Kimlik No (tax identification number): 10 digits, last one is the check digit.
///
/// For `i` in `0..9`: `t = (d[i] + 9 - i) mod 10`, `p = (t * 2^(9 - i)) mod 9` (and `p = 9` when
/// `t != 0 && p == 0`). The check digit is `(10 - (sum of p) mod 10) mod 10`.
///
/// Spec: Gelir İdaresi Başkanlığı (GİB) VKN algorithm, documented at
/// <https://tr.wikipedia.org/wiki/Vergi_kimlik_numarası> and
/// <https://www.gib.gov.tr/>.
pub mod vkn {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, identifier_api};

    identifier_api!(&['-', '.']);

    /// Validates a Vergi Kimlik No and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters or check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[10], "10")?;
        let d = digits(&compact)?;
        let mut sum = 0;

        for (i, digit) in d.iter().take(9).enumerate() {
            let shift = (9 - i) as u32;
            let t = (digit + shift) % 10;
            let mut p = (t * (1 << shift)) % 9;
            if t != 0 && p == 0 {
                p = 9;
            }
            sum += p;
        }

        if (10 - sum % 10) % 10 != d[9] {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// The canonical display form (the plain 10 digits).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        validate(value)
    }
}
