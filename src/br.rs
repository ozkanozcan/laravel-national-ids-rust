//! Brazil: CPF and CNPJ (numeric and the alphanumeric format from July 2026).

/// CPF (Cadastro de Pessoas Físicas): 11 digits, two check digits (modulo 11), formatted
/// `000.000.000-00`. Numbers with all digits equal are rejected.
///
/// The ninth digit of a CPF encodes the fiscal region of registration (not exposed).
///
/// Spec: Receita Federal do Brasil, CPF; algorithm as published on the agency's validation pages and
/// described at <https://www.gov.br/receitafederal/pt-br/assuntos/orientacao-tributaria/cadastros/cpf>.
pub mod cpf {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api};

    identifier_api!(&['.', '-']);

    fn check_digit(digits: &[u32]) -> u32 {
        let start = digits.len() as u32 + 1;
        let sum: u32 = digits.iter().enumerate().map(|(i, d)| d * (start - i as u32)).sum();
        let digit = 11 - sum % 11;
        if digit >= 10 { 0 } else { digit }
    }

    /// Validates a CPF and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, repetition or a check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[11], "11")?;
        let d = digits(&compact)?;

        if d.iter().all(|digit| *digit == d[0]) {
            return Err(Error::InvalidFormat("all digits are equal"));
        }

        if check_digit(&d[..9]) != d[9] || check_digit(&d[..10]) != d[10] {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Formats as `000.000.000-00`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        let compact = validate(value)?;
        let body = group(&compact[..9], &[3, 3, 3], ".");

        Ok(format!("{body}-{}", &compact[9..]))
    }
}

/// CNPJ (Cadastro Nacional da Pessoa Jurídica): 14 characters, formatted `00.000.000/0000-00`.
///
/// The first 12 characters are the base (8) and the branch order (4). From July 2026 the Receita
/// Federal issues **alphanumeric** CNPJs: the first 12 positions may contain the letters `A` to `Z`
/// next to digits, the last two (check digits) are always digits. The check digits keep the modulo
/// 11 algorithm; a character's value is its ASCII code minus 48 (`0` to `9` are 0 to 9, `A` is 17,
/// `Z` is 42). Existing numeric CNPJs stay valid. Numbers with all characters equal are rejected.
///
/// Spec: Receita Federal, Nota Técnica Conjunta COCAD/SUBTI/RFB nº 49/2024 (CNPJ alfanumérico) and
/// Instrução Normativa RFB nº 2.229/2024, see
/// <https://www.gov.br/receitafederal/pt-br/acesso-a-informacao/acoes-e-programas/programas-e-atividades/cnpj-alfanumerico>.
pub mod cnpj {
    use crate::error::{Error, Result};
    use crate::util::{ensure_len, group, identifier_api};

    identifier_api!(&['.', '-', '/']);

    const WEIGHTS_FIRST: [u32; 12] = [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    const WEIGHTS_SECOND: [u32; 13] = [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];

    fn value_of(c: char) -> Option<u32> {
        if c.is_ascii_digit() || c.is_ascii_uppercase() {
            Some(c as u32 - 48)
        } else {
            None
        }
    }

    fn check_digit(values: &[u32], weights: &[u32]) -> u32 {
        let sum: u32 = values.iter().zip(weights).map(|(v, w)| v * w).sum();
        let rest = sum % 11;
        if rest < 2 { 0 } else { 11 - rest }
    }

    /// Validates a numeric or alphanumeric CNPJ and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, repetition or a check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[14], "14")?;
        let values: Vec<u32> = compact
            .chars()
            .map(|c| value_of(c).ok_or(Error::InvalidCharacters))
            .collect::<Result<_>>()?;

        if !compact.chars().skip(12).all(|c| c.is_ascii_digit()) {
            return Err(Error::InvalidFormat("the two check digits must be digits"));
        }

        if values.iter().all(|v| *v == values[0]) {
            return Err(Error::InvalidFormat("all characters are equal"));
        }

        let first = check_digit(&values[..12], &WEIGHTS_FIRST);
        let second = check_digit(&values[..13], &WEIGHTS_SECOND);

        if first != values[12] || second != values[13] {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Whether the value is a valid CNPJ that uses letters (the new format).
    #[must_use]
    pub fn is_alphanumeric(value: &str) -> bool {
        validate(value).is_ok_and(|compact| compact.chars().any(|c| c.is_ascii_uppercase()))
    }

    /// Formats as `00.000.000/0000-00`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        let compact = validate(value)?;
        let body = group(&compact[..8], &[2, 3, 3], ".");

        Ok(format!("{body}/{}-{}", &compact[8..12], &compact[12..]))
    }
}
