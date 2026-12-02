//! Portugal: NIF.

/// NIF (Número de Identificação Fiscal): 9 digits, the last is a modulo 11 check digit over the
/// first eight with weights 9 down to 2 (`11 - sum mod 11`, results of 10 and 11 become 0).
///
/// The first digits identify the holder type (`1 2 3` individuals, `45` non-resident individuals,
/// `5` companies, `6` public bodies, `7x` and `9x` special entities, `8` legacy sole traders). The
/// allocation changes over time, so only the unused leading digits `0` and `4` (other than `45`)
/// are rejected.
///
/// Spec: Autoridade Tributária e Aduaneira, NIF structure,
/// <https://www.portaldasfinancas.gov.pt/> and the algorithm described at
/// <https://pt.wikipedia.org/wiki/N%C3%BAmero_de_identifica%C3%A7%C3%A3o_fiscal>.
pub mod nif {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api, weighted_sum};

    identifier_api!(&['-', '.']);

    /// Validates a NIF (a leading `PT` country prefix is accepted) and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, leading digits or check digit is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let mut compact = compact(value);
        if let Some(rest) = compact.strip_prefix("PT") {
            compact = rest.to_owned();
        }
        ensure_len(&compact, &[9], "9")?;
        let d = digits(&compact)?;

        if d[0] == 0 || (d[0] == 4 && d[1] != 5) {
            return Err(Error::InvalidComponent("unassigned leading digits"));
        }

        let sum = weighted_sum(&d[..8], &[9, 8, 7, 6, 5, 4, 3, 2]);
        let check = match 11 - sum % 11 {
            10 | 11 => 0,
            other => other,
        };

        if check != d[8] {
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
