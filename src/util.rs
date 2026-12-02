//! Shared helpers: normalization, digit handling, date checks and the checksum algorithms.

use crate::error::{Error, Result};
use crate::info::{BirthDate, Sex};

/// Generates `compact` and `is_valid` for an identifier module that has a `validate` function.
macro_rules! identifier_api {
    ($separators:expr) => {
        /// Normalizes a value: removes whitespace and the identifier's usual separators and
        /// upper-cases ASCII letters. Never fails and does not validate.
        #[must_use]
        pub fn compact(value: &str) -> String {
            $crate::util::compact(value, $separators)
        }

        /// Whether the value is valid.
        #[must_use]
        pub fn is_valid(value: &str) -> bool {
            validate(value).is_ok()
        }
    };
}
pub(crate) use identifier_api;

pub(crate) fn compact(value: &str, separators: &[char]) -> String {
    value
        .chars()
        .filter(|c| !c.is_whitespace() && !separators.contains(c))
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Rejects empty values, non-ASCII values and lengths that are not in `allowed`.
pub(crate) fn ensure_len(value: &str, allowed: &[usize], expected: &'static str) -> Result<()> {
    if value.is_empty() {
        return Err(Error::Empty);
    }

    // Everything after this point may slice by byte offsets.
    if !value.is_ascii() {
        return Err(Error::InvalidCharacters);
    }

    let found = value.len();

    if allowed.contains(&found) {
        Ok(())
    } else {
        Err(Error::InvalidLength { found, expected })
    }
}

/// Parses an all-digit string.
pub(crate) fn digits(value: &str) -> Result<Vec<u32>> {
    value
        .chars()
        .map(|c| c.to_digit(10).ok_or(Error::InvalidCharacters))
        .collect()
}

/// A number from a slice of digits.
pub(crate) fn number(digits: &[u32]) -> u64 {
    digits.iter().fold(0, |acc, digit| acc * 10 + u64::from(*digit))
}

pub(crate) fn weighted_sum(digits: &[u32], weights: &[u32]) -> u32 {
    digits.iter().zip(weights).map(|(digit, weight)| digit * weight).sum()
}

/// Inserts `separator` between groups of the given sizes. Remaining characters are appended.
pub(crate) fn group(value: &str, sizes: &[usize], separator: &str) -> String {
    let mut out = String::with_capacity(value.len() + sizes.len());
    let mut chars = value.chars();

    for (index, size) in sizes.iter().enumerate() {
        if index > 0 {
            out.push_str(separator);
        }
        out.extend(chars.by_ref().take(*size));
    }

    let rest: String = chars.collect();
    if !rest.is_empty() {
        out.push_str(&rest);
    }

    out
}

pub(crate) const fn is_leap(year: u16) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

pub(crate) const fn days_in_month(month: u8, leap: bool) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// A date whose century is known.
pub(crate) fn full_date(year: u16, month: u8, day: u8) -> Result<BirthDate> {
    if (1..=12).contains(&month) && day >= 1 && day <= days_in_month(month, is_leap(year)) {
        Ok(BirthDate {
            year: Some(year),
            year_in_century: (year % 100) as u8,
            month,
            day: Some(day),
        })
    } else {
        Err(Error::InvalidDate)
    }
}

/// A date with two year digits only. 29 February is accepted when some century makes it real.
pub(crate) fn partial_date(year_in_century: u8, month: u8, day: u8) -> Result<BirthDate> {
    let leap = year_in_century.is_multiple_of(4);

    if (1..=12).contains(&month) && day >= 1 && day <= days_in_month(month, leap) {
        Ok(BirthDate {
            year: None,
            year_in_century,
            month,
            day: Some(day),
        })
    } else {
        Err(Error::InvalidDate)
    }
}

/// Takes two digits as a number.
pub(crate) fn two(digits: &[u32]) -> u8 {
    (digits[0] * 10 + digits[1]) as u8
}

pub(crate) fn sex_from_odd(odd_is_male: bool, digit: u32) -> Sex {
    if (digit % 2 == 1) == odd_is_male {
        Sex::Male
    } else {
        Sex::Female
    }
}

/// The Luhn check over a digit string (the last digit is the check digit).
pub(crate) fn luhn_valid(digits: &[u32]) -> bool {
    let mut sum = 0;

    for (index, digit) in digits.iter().rev().enumerate() {
        if index % 2 == 1 {
            let doubled = digit * 2;
            sum += if doubled > 9 { doubled - 9 } else { doubled };
        } else {
            sum += digit;
        }
    }

    !digits.is_empty() && sum % 10 == 0
}

const VERHOEFF_D: [[u8; 10]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 2, 3, 4, 0, 6, 7, 8, 9, 5],
    [2, 3, 4, 0, 1, 7, 8, 9, 5, 6],
    [3, 4, 0, 1, 2, 8, 9, 5, 6, 7],
    [4, 0, 1, 2, 3, 9, 5, 6, 7, 8],
    [5, 9, 8, 7, 6, 0, 4, 3, 2, 1],
    [6, 5, 9, 8, 7, 1, 0, 4, 3, 2],
    [7, 6, 5, 9, 8, 2, 1, 0, 4, 3],
    [8, 7, 6, 5, 9, 3, 2, 1, 0, 4],
    [9, 8, 7, 6, 5, 4, 3, 2, 1, 0],
];

const VERHOEFF_P: [[u8; 10]; 8] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    [1, 5, 7, 6, 2, 8, 3, 0, 9, 4],
    [5, 8, 0, 3, 7, 9, 6, 1, 4, 2],
    [8, 9, 1, 6, 0, 4, 3, 5, 2, 7],
    [9, 4, 5, 3, 1, 2, 6, 8, 7, 0],
    [4, 2, 8, 6, 5, 7, 3, 9, 0, 1],
    [2, 7, 9, 3, 8, 0, 6, 4, 1, 5],
    [7, 0, 4, 6, 9, 1, 3, 2, 5, 8],
];

/// The Verhoeff check over a digit string (the last digit is the check digit).
pub(crate) fn verhoeff_valid(digits: &[u32]) -> bool {
    let mut c = 0_u8;

    for (index, digit) in digits.iter().rev().enumerate() {
        let permuted = VERHOEFF_P[index % 8][*digit as usize % 10];
        c = VERHOEFF_D[c as usize][permuted as usize];
    }

    !digits.is_empty() && c == 0
}

/// The ISO 7064 mod 11,10 check digit over `digits`.
pub(crate) fn iso7064_mod_11_10(digits: &[u32]) -> u32 {
    let mut product = 10;

    for digit in digits {
        let mut sum = (digit + product) % 10;
        if sum == 0 {
            sum = 10;
        }
        product = (sum * 2) % 11;
    }

    let check = 11 - product;
    if check == 10 { 0 } else { check }
}
