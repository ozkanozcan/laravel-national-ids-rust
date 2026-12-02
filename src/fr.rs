//! France: SIREN, SIRET and NIR.

/// SIREN: 9 digits identifying a company, Luhn check digit, written `123 456 789`.
///
/// Spec: INSEE, <https://www.insee.fr/fr/metadonnees/definition/c1841> (Luhn algorithm as described
/// by INSEE for SIREN and SIRET).
pub mod siren {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api, luhn_valid};

    identifier_api!(&['-', '.']);

    /// Validates a SIREN and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters or check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[9], "9")?;
        let d = digits(&compact)?;

        if d.iter().all(|digit| *digit == 0) {
            return Err(Error::InvalidFormat("all digits are zero"));
        }
        if !luhn_valid(&d) {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Formats as `123 456 789`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        Ok(group(&validate(value)?, &[3, 3, 3], " "))
    }
}

/// SIRET: 14 digits, the SIREN plus a 5 digit establishment number (NIC), Luhn check digit,
/// written `123 456 789 01234`. Both the SIREN part and the whole number must pass the Luhn check. La Poste (SIREN `356000000`) uses its own rule: the digit sum must
/// be a multiple of 5.
///
/// Spec: INSEE, <https://www.insee.fr/fr/metadonnees/definition/c1841>.
pub mod siret {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api, luhn_valid};

    identifier_api!(&['-', '.']);

    /// Validates a SIRET and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters or check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[14], "14")?;
        let d = digits(&compact)?;

        if d[..9].iter().all(|digit| *digit == 0) {
            return Err(Error::InvalidFormat("the SIREN is zero"));
        }

        let valid = if compact.starts_with("356000000") {
            d.iter().sum::<u32>() % 5 == 0
        } else {
            luhn_valid(&d[..9]) && luhn_valid(&d)
        };

        if valid {
            Ok(compact)
        } else {
            Err(Error::InvalidChecksum)
        }
    }

    /// Formats as `123 456 789 01234`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        Ok(group(&validate(value)?, &[3, 3, 3, 5], " "))
    }
}

/// NIR (numéro de sécurité sociale, INSEE): 13 digits and a 2 digit key, `key = 97 - (number mod 97)`.
///
/// Structure: sex (1 or 2; 3, 4, 7, 8 for provisional numbers), year (2), month (2), department
/// (2, `2A` or `2B` for Corsica; 99 for births abroad), commune (3), order (3), key (2). For Corsica
/// `2A` counts as 19 and `2B` as 18 in the key computation. Months `20` to `99` stand for special
/// cases and are accepted; the NIR carries no day of birth.
///
/// Spec: INSEE, <https://www.insee.fr/fr/metadonnees/definition/c1409> and the key rule at
/// <https://www.insee.fr/fr/information/2407049>.
pub mod nir {
    use crate::error::{Error, Result};
    use crate::info::{BirthDate, Info, Sex};
    use crate::util::{digits, ensure_len, group, identifier_api, number, two};

    identifier_api!(&['-', '.']);

    fn base_and_key(compact: &str) -> Result<(u64, u64)> {
        let department = match &compact[5..7] {
            "2A" => "19",
            "2B" => "18",
            other => other,
        };
        let base = format!("{}{department}{}", &compact[..5], &compact[7..13]);

        Ok((number(&digits(&base)?), number(&digits(&compact[13..])?)))
    }

    /// Validates a NIR and returns its compact form (15 characters).
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, structure or key is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[15], "15")?;

        if !matches!(compact.chars().next(), Some('1' | '2' | '3' | '4' | '7' | '8')) {
            return Err(Error::InvalidComponent("unknown first digit"));
        }

        let (base, key) = base_and_key(&compact)?;
        let month = two(&digits(&compact[3..5])?);
        let department = &compact[5..7];

        if month == 0 || (13..=19).contains(&month) {
            return Err(Error::InvalidComponent("month"));
        }
        if department == "00" {
            return Err(Error::InvalidComponent("department"));
        }
        if key == 0 || key != 97 - base % 97 {
            return Err(Error::InvalidChecksum);
        }

        Ok(compact)
    }

    /// Decodes sex (first digit 1 or 2), year and month, and the department code.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn parse(value: &str) -> Result<Info> {
        let compact = validate(value)?;
        let d = digits(&compact[..5])?;
        let month = two(&d[3..5]);
        let birth_date = (1..=12).contains(&month).then_some(BirthDate {
            year: None,
            year_in_century: two(&d[1..3]),
            month,
            day: None,
        });
        let sex = match d[0] {
            1 => Some(Sex::Male),
            2 => Some(Sex::Female),
            _ => None,
        };

        Ok(Info {
            birth_date,
            sex,
            place: Some(compact[5..7].to_owned()),
        })
    }

    /// Formats as `1 84 12 76 451 089 46`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        Ok(group(&validate(value)?, &[1, 2, 2, 2, 3, 3, 2], " "))
    }
}
