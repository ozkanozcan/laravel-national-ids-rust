//! United States: SSN and EIN.

/// Social Security number: `AAA-GG-SSSS`, 9 digits.
///
/// **Format and allocation rules only** (there is no check digit): the area number is not `000`,
/// `666` or `900` to `999`, the group is not `00` and the serial is not `0000`. Since the 2011
/// randomization the area no longer identifies a state, so none is decoded.
///
/// Spec: Social Security Administration, "Social Security Number Randomization",
/// <https://www.ssa.gov/employer/randomization.html>.
pub mod ssn {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api, number};

    identifier_api!(&['-']);

    /// Validates an SSN and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters or the area, group or serial is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[9], "9")?;
        let d = digits(&compact)?;
        let area = number(&d[..3]);

        if area == 0 || area == 666 || area >= 900 {
            return Err(Error::InvalidComponent("area number"));
        }
        if d[3] == 0 && d[4] == 0 {
            return Err(Error::InvalidComponent("group number"));
        }
        if d[5..].iter().all(|digit| *digit == 0) {
            return Err(Error::InvalidComponent("serial number"));
        }

        Ok(compact)
    }

    /// Formats as `123-45-6789`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        Ok(group(&validate(value)?, &[3, 2, 4], "-"))
    }
}

/// Employer Identification Number: `XX-XXXXXXX`, 9 digits whose two digit prefix must be one the
/// IRS assigns. There is no check digit.
///
/// Spec: IRS, "How EINs are assigned and valid EIN prefixes",
/// <https://www.irs.gov/businesses/small-businesses-self-employed/how-eins-are-assigned-and-valid-ein-prefixes>.
pub mod ein {
    use crate::error::{Error, Result};
    use crate::util::{digits, ensure_len, group, identifier_api};

    identifier_api!(&['-']);

    const PREFIXES: [u32; 83] = [
        1, 2, 3, 4, 5, 6, 10, 11, 12, 13, 14, 15, 16, 20, 21, 22, 23, 24, 25, 26, 27, 30, 31, 32, 33, 34, 35, 36, 37,
        38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66,
        67, 68, 71, 72, 73, 74, 75, 76, 77, 80, 81, 82, 83, 84, 85, 86, 87, 88, 90, 91, 92, 93, 94, 95, 98, 99,
    ];

    /// Validates an EIN and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters or prefix is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[9], "9")?;
        let d = digits(&compact)?;

        if !PREFIXES.contains(&(d[0] * 10 + d[1])) {
            return Err(Error::InvalidComponent("prefix"));
        }

        Ok(compact)
    }

    /// Formats as `12-3456789`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        Ok(group(&validate(value)?, &[2, 7], "-"))
    }
}
