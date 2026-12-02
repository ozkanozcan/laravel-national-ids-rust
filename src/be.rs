//! Belgium: national register number (Rijksregisternummer, numéro national).

/// National register number: 11 digits `YYMMDD-SSS-CC`. The check number `CC` is
/// `97 - (YYMMDDSSS mod 97)`; for people born in 2000 or later the nine digits are prefixed with a
/// `2` first. The birth date part may contain a `00` month or day when the date is unknown, and
/// months increased by 20 or 40 mark "bis" numbers (no sex information).
///
/// Encoded data: birth date (century resolved through the check number) and sex (the sequence
/// number `SSS` is odd for men, even for women). See [`parse`].
///
/// Spec: Rijksregister / Registre national, "Structure of the national number",
/// <https://www.ibz.rrn.fgov.be/> and the Royal Decree of 8 February 1983.
pub mod national_number {
    use crate::error::{Error, Result};
    use crate::info::{BirthDate, Info};
    use crate::util::{digits, ensure_len, identifier_api, number, partial_date, sex_from_odd, two};

    identifier_api!(&['-', '.']);

    /// The century in which the check number matches, `19` or `20`.
    fn century(d: &[u32]) -> Option<u16> {
        let base = number(&d[..9]);
        let check = number(&d[9..]);

        if 97 - base % 97 == check {
            Some(19)
        } else if 97 - (base + 2_000_000_000) % 97 == check {
            Some(20)
        } else {
            None
        }
    }

    /// The month with the bis offset removed, or `None` when it is out of range.
    fn plain_month(month: u8) -> Option<u8> {
        match month {
            0..=12 => Some(month),
            20..=32 => Some(month - 20),
            40..=52 => Some(month - 40),
            _ => None,
        }
    }

    /// Validates a national number and returns its compact form.
    ///
    /// # Errors
    ///
    /// The [`Error`] says whether the length, characters, date part or check number is wrong.
    pub fn validate(value: &str) -> Result<String> {
        let compact = compact(value);
        ensure_len(&compact, &[11], "11")?;
        let d = digits(&compact)?;
        plain_month(two(&d[2..4])).ok_or(Error::InvalidDate)?;
        let day = two(&d[4..6]);

        if day > 31 {
            return Err(Error::InvalidDate);
        }
        // Like python-stdnum, a day that does not exist in the month counts as "unknown day"
        // (the day counter of a birth date can run out), so only the ranges are checked.

        century(&d).ok_or(Error::InvalidChecksum)?;

        Ok(compact)
    }

    /// Decodes the birth date (when month and day are known) and the sex (when not a bis number).
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn parse(value: &str) -> Result<Info> {
        let compact = validate(value)?;
        let d = digits(&compact)?;
        let raw_month = two(&d[2..4]);
        let month = plain_month(raw_month).unwrap_or(0);
        let day = two(&d[4..6]);
        let year_in_century = two(&d[0..2]);
        let century = century(&d).unwrap_or(19);

        let known = month != 0 && day != 0 && partial_date(year_in_century, month, day).is_ok();
        let birth_date = known.then_some(BirthDate {
            year: Some(century * 100 + u16::from(year_in_century)),
            year_in_century,
            month,
            day: Some(day),
        });
        let sex = (raw_month <= 12).then(|| sex_from_odd(true, d[8]));

        Ok(Info {
            birth_date,
            sex,
            place: None,
        })
    }

    /// Formats as `YY.MM.DD-SSS.CC`.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`].
    pub fn format(value: &str) -> Result<String> {
        let c = validate(value)?;

        Ok(format!(
            "{}.{}.{}-{}.{}",
            &c[0..2],
            &c[2..4],
            &c[4..6],
            &c[6..9],
            &c[9..11]
        ))
    }
}
