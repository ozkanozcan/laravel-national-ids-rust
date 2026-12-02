//! Mexico: RFC and CURP.

fn compact_unicode(value: &str, separators: &[char]) -> String {
    value
        .chars()
        .filter(|c| !c.is_whitespace() && !separators.contains(c))
        .flat_map(char::to_uppercase)
        .collect()
}

/// RFC (Registro Federal de Contribuyentes): 12 characters for legal entities (3 letters) or 13
/// for individuals (4 letters), then a six digit date `YYMMDD`, a two character homoclave and a
/// check character. Letters may include `&` and `Ñ`.
///
/// The check character is a modulo 11 over the first 12 characters (left padded with a space for
/// 12 character RFCs), using the SAT alphabet `0-9 A-N & O-Z space Ñ` and weights 13 down to 2:
/// `11 - sum mod 11`, where 11 is `0` and 10 is `A`.
///
/// Notes: the check character is not guaranteed by the SAT for every historic RFC, so
/// [`validate`](rfc::validate) checks structure and date only (like python-stdnum) and
/// [`validate_strict`](rfc::validate_strict) adds the check character. The word filter the SAT applies to the name part is
/// not implemented. The date has two year digits (no century).
///
/// Spec: SAT, Anexo 2 de la Resolución Miscelánea Fiscal and "Estructura del RFC",
/// <https://www.sat.gob.mx/aplicacion/29073/valida-la-clave-del-registro-federal-de-contribuyentes-(rfc)>.
pub mod rfc {
    use super::compact_unicode;
    use crate::error::{Error, Result};
    use crate::util::partial_date;

    const ALPHABET: &str = "0123456789ABCDEFGHIJKLMN&OPQRSTUVWXYZ Ñ";

    /// Normalizes a value: removes whitespace, `-` and `_`, and upper-cases.
    #[must_use]
    pub fn compact(value: &str) -> String {
        compact_unicode(value, &['-', '_'])
    }

    /// Whether the value is valid.
    #[must_use]
    pub fn is_valid(value: &str) -> bool {
        validate(value).is_ok()
    }

    fn check_char(chars: &[char]) -> Option<char> {
        let mut padded = vec![' '; 12usize.saturating_sub(chars.len())];
        padded.extend_from_slice(chars);

        let mut sum = 0_usize;
        for (index, c) in padded.iter().enumerate() {
            sum += ALPHABET.chars().position(|a| a == *c)? * (13 - index);
        }

        match 11 - sum % 11 {
            11 => Some('0'),
            10 => Some('A'),
            digit => char::from_digit(digit as u32, 10),
        }
    }

    /// Validates the structure and date of an RFC and returns its compact form. The check
    /// character is **not** verified here, because the SAT does not guarantee it for every
    /// registration; use [`validate_strict`] to verify it too.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, structure or date is wrong.
    pub fn validate(value: &str) -> Result<String> {
        structure(value).map(|(compact, _)| compact)
    }

    /// Like [`validate`], and also verifies the check character.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`], or with [`Error::InvalidChecksum`].
    pub fn validate_strict(value: &str) -> Result<String> {
        let (compact, chars) = structure(value)?;
        let last = chars.last().copied().ok_or(Error::Empty)?;

        if check_char(&chars[..chars.len() - 1]) != Some(last) {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    fn structure(value: &str) -> Result<(String, Vec<char>)> {
        let compact = compact(value);
        let chars: Vec<char> = compact.chars().collect();

        if chars.is_empty() {
            return Err(Error::Empty);
        }
        if !matches!(chars.len(), 12 | 13) {
            return Err(Error::InvalidLength {
                found: chars.len(),
                expected: "12 or 13",
            });
        }

        let letters = chars.len() - 9;
        let is_name = |c: &char| c.is_ascii_uppercase() || matches!(c, '&' | 'Ñ');

        if !chars[..letters].iter().all(is_name) {
            return Err(Error::InvalidFormat("the name part must be letters"));
        }

        let date: Vec<u32> = chars[letters..letters + 6]
            .iter()
            .map(|c| {
                c.to_digit(10)
                    .ok_or(Error::InvalidFormat("the date part must be digits"))
            })
            .collect::<Result<_>>()?;
        partial_date(
            (date[0] * 10 + date[1]) as u8,
            (date[2] * 10 + date[3]) as u8,
            (date[4] * 10 + date[5]) as u8,
        )?;

        if !chars[letters + 6..]
            .iter()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        {
            return Err(Error::InvalidCharacters);
        }

        Ok((compact, chars))
    }

    /// The canonical display form (the 12 or 13 characters).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        validate(value)
    }
}

/// CURP (Clave Única de Registro de Población): 18 characters: four letters from the name, a six
/// digit birth date `YYMMDD`, the sex (`H` man, `M` woman, `X` non-binary), a two letter state code
/// (`NE` for births abroad), three internal consonants, a homoclave (a digit for births up to 1999,
/// a letter from 2000) and a check digit.
///
/// The check digit is `(10 - sum mod 10) mod 10` over the first 17 characters with the alphabet
/// `0-9 A-N Ñ O-Z` (value = position) and weights 18 down to 2.
///
/// Encoded data: birth date (the homoclave resolves the century), sex and the state code. See
/// [`parse`].
///
/// Spec: RENAPO, "Instructivo normativo para la asignación de la CURP" (DOF 18-oct-2021),
/// <https://www.gob.mx/segob/documentos/instructivo-normativo-para-la-asignacion-de-la-clave-unica-de-registro-de-poblacion>.
pub mod curp {
    use super::compact_unicode;
    use crate::error::{Error, Result};
    use crate::info::{BirthDate, Info, Sex};
    use crate::util::full_date;

    const ALPHABET: &str = "0123456789ABCDEFGHIJKLMNÑOPQRSTUVWXYZ";
    const STATES: [&str; 33] = [
        "AS", "BC", "BS", "CC", "CL", "CM", "CS", "CH", "DF", "DG", "GT", "GR", "HG", "JC", "MC", "MN", "MS", "NT",
        "NL", "OC", "PL", "QT", "QR", "SP", "SL", "SR", "TC", "TS", "TL", "VZ", "YN", "ZS", "NE",
    ];

    /// Normalizes a value: removes whitespace, `-` and `_`, and upper-cases.
    #[must_use]
    pub fn compact(value: &str) -> String {
        compact_unicode(value, &['-', '_'])
    }

    /// Whether the value is valid.
    #[must_use]
    pub fn is_valid(value: &str) -> bool {
        validate(value).is_ok()
    }

    fn date(chars: &[char]) -> Result<BirthDate> {
        let digit = |c: &char| {
            c.to_digit(10)
                .ok_or(Error::InvalidFormat("the date part must be digits"))
        };
        let yy = digit(&chars[4])? * 10 + digit(&chars[5])?;
        let month = (digit(&chars[6])? * 10 + digit(&chars[7])?) as u8;
        let day = (digit(&chars[8])? * 10 + digit(&chars[9])?) as u8;
        let century = if chars[16].is_ascii_digit() { 1900 } else { 2000 };

        full_date(century + yy as u16, month, day)
    }

    /// Validates a CURP and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, structure, date, sex, state or check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        let chars: Vec<char> = compact.chars().collect();

        if chars.is_empty() {
            return Err(Error::Empty);
        }
        if chars.len() != 18 {
            return Err(Error::InvalidLength {
                found: chars.len(),
                expected: "18",
            });
        }

        let upper = |range: std::ops::Range<usize>| chars[range].iter().all(char::is_ascii_uppercase);

        if !upper(0..4) || !upper(13..16) {
            return Err(Error::InvalidFormat("expected letters in the name parts"));
        }
        if !matches!(chars[10], 'H' | 'M' | 'X') {
            return Err(Error::InvalidComponent("sex"));
        }
        let state: String = chars[11..13].iter().collect();
        if !STATES.contains(&state.as_str()) {
            return Err(Error::InvalidComponent("state"));
        }
        if !chars[16].is_ascii_uppercase() && !chars[16].is_ascii_digit() {
            return Err(Error::InvalidCharacters);
        }

        date(&chars)?;

        let mut sum = 0_usize;
        for (index, c) in chars[..17].iter().enumerate() {
            sum += ALPHABET.chars().position(|a| a == *c).ok_or(Error::InvalidCharacters)? * (18 - index);
        }
        let expected = (10 - sum % 10) % 10;

        if chars[17].to_digit(10).map(|digit| digit as usize) != Some(expected) {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Decodes the birth date, the sex (`X` gives `None`) and the state code.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn parse(value: &str) -> Result<Info> {
        let compact = validate(value)?;
        let chars: Vec<char> = compact.chars().collect();

        Ok(Info {
            birth_date: Some(date(&chars)?),
            sex: match chars[10] {
                'H' => Some(Sex::Male),
                'M' => Some(Sex::Female),
                _ => None,
            },
            place: Some(chars[11..13].iter().collect()),
        })
    }

    /// The canonical display form (the 18 characters).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        validate(value)
    }
}
