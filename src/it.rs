//! Italy: Codice Fiscale and Partita IVA.

/// Partita IVA (VAT number): 11 digits, Luhn check digit. The first seven digits are the company
/// number (not all zero) and digits 8 to 10 the issuing office (`001` to `100`, `120`, `121`, `888` or
/// `999`).
///
/// Spec: Agenzia delle Entrate, see
/// <https://www.agenziaentrate.gov.it/portale/web/guest/schede/istanze/richiesta-ts_cf/informazioni-codificazione-pf>
/// and the algorithm in DPR 605/1973 art. 35 (Luhn).
pub mod partita_iva {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, identifier_api, luhn_valid};

    identifier_api!(&['-', '.']);

    /// Validates a Partita IVA (a leading `IT` prefix is accepted) and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, office code or check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let mut compact = compact(value);
        if let Some(rest) = compact.strip_prefix("IT") {
            compact = rest.to_owned();
        }
        ensure_len(&compact, &[11], "11")?;
        let d = digits(&compact)?;

        if d[..7].iter().all(|digit| *digit == 0) {
            return Err(Error::InvalidComponent("the company number is zero"));
        }

        let office = d[7] * 100 + d[8] * 10 + d[9];
        if !(1..=100).contains(&office) && !matches!(office, 120 | 121 | 888 | 999) {
            return Err(Error::InvalidComponent("unknown issuing office"));
        }

        if !luhn_valid(&d) {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Formats as `12345678903` (Italy writes the Partita IVA without separators).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        validate(value)
    }
}

/// Codice Fiscale: the 16 character code of natural persons (surname, name, birth date, sex, place
/// and a check letter). Omocodia (digits replaced by the letters `LMNPQRSTUV`) is supported. The
/// 11 digit numeric code of legal entities is accepted too and validated like a Partita IVA.
///
/// The check letter is computed from the first 15 characters: characters at odd positions
/// (1-based) are mapped through the official table, characters at even positions count as their
/// digit or alphabet index, and the sum `mod 26` is the check letter.
///
/// Encoded data: the birth month letter (`ABCDEHLMPRST`), the day (plus 40 for women), two year
/// digits (no century) and the Belfiore code of the birth place. See [`parse`].
///
/// Spec: Decreto Ministeriale 23 dicembre 1976 (Ministero delle Finanze), summarized by the
/// Agenzia delle Entrate at
/// <https://www.agenziaentrate.gov.it/portale/web/guest/schede/istanze/richiesta-ts_cf/informazioni-codificazione-pf>.
pub mod codice_fiscale {
    use crate::error::{Error, Result};
    use crate::info::{Info, Sex};
    use crate::util::{identifier_api, partial_date};

    identifier_api!(&['-', '.']);

    const MONTHS: &str = "ABCDEHLMPRST";
    const OMOCODIA: &str = "LMNPQRSTUV";
    const ODD: [u32; 26] = [
        1, 0, 5, 7, 9, 13, 15, 17, 19, 21, 2, 4, 18, 20, 11, 3, 6, 8, 12, 14, 16, 10, 22, 25, 24, 23,
    ];
    const OMOCODIA_POSITIONS: [usize; 7] = [6, 7, 9, 10, 12, 13, 14];

    fn value_of(c: char, odd: bool) -> Option<u32> {
        let index = if c.is_ascii_digit() {
            c as u32 - '0' as u32
        } else if c.is_ascii_uppercase() {
            c as u32 - 'A' as u32
        } else {
            return None;
        };

        if !odd {
            return Some(index);
        }

        // Digits and letters share the table: `0` to `9` map like `A` to `J`.
        ODD.get(index as usize).copied()
    }

    /// Replaces omocodia letters by the digits they stand for.
    fn decode(chars: &mut [char]) -> Result<()> {
        for position in OMOCODIA_POSITIONS {
            let c = chars[position];

            if let Some(digit) = OMOCODIA.find(c) {
                chars[position] = char::from_digit(digit as u32, 10).ok_or(Error::InvalidCharacters)?;
            } else if !c.is_ascii_digit() {
                return Err(Error::InvalidFormat("expected a digit or an omocodia letter"));
            }
        }

        Ok(())
    }

    /// Validates a Codice Fiscale and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, structure, birth date or check letter is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);

        if compact.len() == 11 && compact.chars().all(|c| c.is_ascii_digit()) {
            return super::partita_iva::validate(&compact);
        }

        crate::util::ensure_len(&compact, &[16], "16 (or 11 digits for legal entities)")?;

        if !compact.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(Error::InvalidCharacters);
        }

        let mut chars: Vec<char> = compact.chars().collect();

        if !chars[..6].iter().all(char::is_ascii_uppercase) {
            return Err(Error::InvalidFormat("the name part must be letters"));
        }
        if !MONTHS.contains(chars[8]) {
            return Err(Error::InvalidFormat("unknown month letter"));
        }
        if !chars[11].is_ascii_uppercase() || !chars[15].is_ascii_uppercase() {
            return Err(Error::InvalidFormat(
                "expected letters at the place and check positions",
            ));
        }

        decode(&mut chars)?;
        decoded_date(&chars)?;

        let mut sum = 0;
        for (index, c) in compact.chars().take(15).enumerate() {
            sum += value_of(c, index % 2 == 0).ok_or(Error::InvalidCharacters)?;
        }
        let expected = char::from(b'A' + (sum % 26) as u8);

        if chars_last(&compact) != Some(expected) {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    fn chars_last(value: &str) -> Option<char> {
        value.chars().last()
    }

    fn decoded_date(chars: &[char]) -> Result<(crate::info::BirthDate, Sex)> {
        let digit = |c: char| c.to_digit(10).ok_or(Error::InvalidCharacters);
        let year = (digit(chars[6])? * 10 + digit(chars[7])?) as u8;
        let month = MONTHS.find(chars[8]).ok_or(Error::InvalidDate)? as u8 + 1;
        let mut day = (digit(chars[9])? * 10 + digit(chars[10])?) as u8;
        let sex = if day > 40 {
            day -= 40;
            Sex::Female
        } else {
            Sex::Male
        };

        Ok((partial_date(year, month, day)?, sex))
    }

    /// Decodes birth date (two digit year), sex and the Belfiore place code.
    ///
    /// Returns an empty [`Info`] for the 11 digit entity form.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn parse(value: &str) -> Result<Info> {
        let compact = validate(value)?;

        if compact.len() == 11 {
            return Ok(Info::default());
        }

        let mut chars: Vec<char> = compact.chars().collect();
        decode(&mut chars)?;
        let (birth_date, sex) = decoded_date(&chars)?;

        Ok(Info {
            birth_date: Some(birth_date),
            sex: Some(sex),
            place: Some(chars[11..15].iter().collect()),
        })
    }

    /// The canonical display form (the 16 characters, upper case, no separators).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        validate(value)
    }
}
