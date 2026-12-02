//! Spain: DNI, NIE and CIF (and the general NIF dispatcher).

const LETTERS: &[u8; 23] = b"TRWAGMYFPDXBNJZSQVHLCKE";

fn control_letter(number: u64) -> char {
    char::from(LETTERS[(number % 23) as usize])
}

/// DNI (Documento Nacional de Identidad) and the NIF of natural persons: 8 digits and a control
/// letter, which is `TRWAGMYFPDXBNJZSQVHLCKE[number mod 23]`.
///
/// Spec: Real Decreto 1553/2005 and the Ministerio del Interior description at
/// <https://www.interior.gob.es/opencms/es/servicios-al-ciudadano/tramites-y-gestiones/dni/calculo-del-digito-de-control-del-nif-nie/>.
pub mod dni {
    use super::control_letter;
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, identifier_api, number};

    identifier_api!(&['-', '.']);

    /// Validates a DNI and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters or control letter is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[9], "9")?;
        let d = digits(&compact[..8])?;
        let letter = compact.chars().last().ok_or(Error::Empty)?;

        if !letter.is_ascii_uppercase() {
            return Err(Error::InvalidCharacters);
        }
        if control_letter(number(&d)) != letter {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// The canonical display form (`12345678Z`).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        validate(value)
    }
}

/// NIE (Número de Identidad de Extranjero): `X`, `Y` or `Z`, 7 digits and a control letter. The
/// leading letter counts as 0, 1 or 2 in front of the digits and the DNI letter table applies.
///
/// Spec: same as [`dni`], <https://www.interior.gob.es/opencms/es/servicios-al-ciudadano/tramites-y-gestiones/dni/calculo-del-digito-de-control-del-nif-nie/>.
pub mod nie {
    use super::control_letter;
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, identifier_api, number};

    identifier_api!(&['-', '.']);

    /// Validates a NIE and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, prefix, characters or control letter is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[9], "9")?;
        let prefix = match compact.chars().next() {
            Some('X') => 0,
            Some('Y') => 1,
            Some('Z') => 2,
            _ => return Err(Error::InvalidFormat("must start with X, Y or Z")),
        };
        let d = digits(&compact[1..8])?;
        let letter = compact.chars().last().ok_or(Error::Empty)?;

        if !letter.is_ascii_uppercase() {
            return Err(Error::InvalidCharacters);
        }
        if control_letter(prefix * 10_000_000 + number(&d)) != letter {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// The canonical display form (`X1234567L`).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        validate(value)
    }
}

/// CIF (Código de Identificación Fiscal) of legal entities, now a NIF as well: an organization
/// letter, 7 digits and a control character.
///
/// The control value is computed from the 7 digits: digits in even positions are summed, digits in
/// odd positions are doubled (digit sum of the result) and summed, `control = (10 - total mod 10)
/// mod 10`. The control may be the digit or the matching letter from `JABCDEFGHI`: official
/// descriptions differ on which organization letters take which, so both are accepted. The special
/// natural-person NIFs starting with `K`, `L` or `M` are not CIFs; [`validate_nif`] handles them.
///
/// Spec: Orden EHA/451/2008 (NIF structure) and the AEAT description at
/// <https://sede.agenciatributaria.gob.es/>.
pub mod cif {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, identifier_api};

    identifier_api!(&['-', '.']);

    const ORGANIZATIONS: &str = "ABCDEFGHJNPQRSUVW";
    const CONTROL_LETTERS: &[u8; 10] = b"JABCDEFGHI";

    /// Validates a CIF (or a `K`, `L`, `M` special NIF) and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, organization letter, characters or control
    /// character is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[9], "9")?;
        let first = compact.chars().next().ok_or(Error::Empty)?;
        let last = compact.chars().last().ok_or(Error::Empty)?;
        let d = digits(&compact[1..8])?;

        if !ORGANIZATIONS.contains(first) {
            return Err(Error::InvalidFormat("unknown organization letter"));
        }

        let mut sum = 0;
        for (index, digit) in d.iter().enumerate() {
            if index % 2 == 0 {
                let doubled = digit * 2;
                sum += doubled / 10 + doubled % 10;
            } else {
                sum += digit;
            }
        }
        let control = (10 - sum % 10) % 10;
        let control_letter = char::from(CONTROL_LETTERS[control as usize]);

        // Sources disagree on which organization letters take a digit and which a letter, so
        // either control character is accepted, like python-stdnum does.
        let ok = match last.to_digit(10) {
            Some(digit) => digit == control,
            None => last == control_letter,
        };

        if ok { Ok(compact) } else { Err(Error::InvalidChecksum) }
    }

    /// The canonical display form (`A58818501`).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        validate(value)
    }
}

/// Validates any Spanish NIF: a DNI, a NIE, a CIF, or a special NIF starting with `K`, `L` or `M`
/// (minors, Spaniards abroad, foreigners without NIE), chosen by the first character.
///
/// # Errors
///
/// Fails like the matching module's `validate`.
pub fn validate_nif(value: &str) -> crate::Result<String> {
    let compact = dni::compact(value);

    match compact.chars().next() {
        Some(c) if c.is_ascii_digit() => dni::validate(value),
        Some('X' | 'Y' | 'Z') => nie::validate(value),
        Some('K' | 'L' | 'M') => {
            crate::util::ensure_len(&compact, &[9], "9")?;
            let d = crate::util::digits(&compact[1..8])?;
            let last = compact.chars().last().unwrap_or(' ');
            if control_letter(crate::util::number(&d)) == last {
                Ok(compact)
            } else {
                Err(crate::Error::InvalidChecksum)
            }
        }
        _ => cif::validate(value),
    }
}
