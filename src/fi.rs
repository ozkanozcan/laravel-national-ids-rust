//! Finland: henkilötunnus.

/// Henkilötunnus (HETU): `DDMMYYCZZZQ`, 11 characters. `C` is the century sign (`+` for 1800s,
/// `-` `Y` `X` `W` `V` `U` for 1900s, `A` `B` `C` `D` `E` `F` for 2000s; the letter signs were added
/// in 2023), `ZZZ` the individual number (`002` to `899`; `900` to `999` are reserved for test and
/// temporary use and rejected) and `Q` the check character
/// `0123456789ABCDEFHJKLMNPRSTUVWXY[(DDMMYYZZZ) mod 31]`.
///
/// Encoded data: birth date (full year) and sex (the individual number is odd for men, even for
/// women). See [`parse`].
///
/// Spec: Digi- ja väestötietovirasto (DVV), "Henkilötunnus",
/// <https://dvv.fi/en/personal-identity-code>.
pub mod hetu {
    use crate::error::{Error, Result};
    use crate::info::{BirthDate, Info};
    use crate::util::{digits, ensure_len, full_date, identifier_api, number, sex_from_odd, two};

    identifier_api!(&[]);

    const CHECK: &[u8; 31] = b"0123456789ABCDEFHJKLMNPRSTUVWXY";

    fn century(sign: char) -> Option<u16> {
        match sign {
            '+' => Some(1800),
            '-' | 'Y' | 'X' | 'W' | 'V' | 'U' => Some(1900),
            'A'..='F' => Some(2000),
            _ => None,
        }
    }

    fn parts(compact: &str) -> Result<(Vec<u32>, BirthDate)> {
        let sign = compact.chars().nth(6).ok_or(Error::Empty)?;
        let century = century(sign).ok_or(Error::InvalidComponent("century sign"))?;
        let mut all = digits(&compact[..6])?;
        all.extend(digits(&compact[7..10])?);
        let date = full_date(century + u16::from(two(&all[4..6])), two(&all[2..4]), two(&all[0..2]))?;

        Ok((all, date))
    }

    /// Validates a henkilötunnus and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, century sign, date, individual number or check
    /// character is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[11], "11")?;
        let (all, _) = parts(&compact)?;
        let individual = number(&all[6..9]);

        if !(2..=899).contains(&individual) {
            return Err(Error::InvalidComponent("individual number"));
        }

        let expected = CHECK[(number(&all) % 31) as usize];
        if compact.as_bytes()[10] != expected {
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
        let (all, birth_date) = parts(&compact)?;

        Ok(Info {
            birth_date: Some(birth_date),
            sex: Some(sex_from_odd(true, all[8])),
            place: None,
        })
    }

    /// The canonical display form (the 11 characters).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        validate(value)
    }
}
