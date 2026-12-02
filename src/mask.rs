//! Masking identifiers for display and logs.

use crate::util::compact;

/// How much of an identifier stays visible when masked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaskStyle {
    /// Characters kept at the start.
    pub visible_start: usize,
    /// Characters kept at the end.
    pub visible_end: usize,
    /// The replacement character.
    pub mask_char: char,
}

impl Default for MaskStyle {
    /// Three characters at the start, two at the end and `*`: `123******01`.
    fn default() -> Self {
        Self {
            visible_start: 3,
            visible_end: 2,
            mask_char: '*',
        }
    }
}

/// Masks a value without knowing its kind, with the default style: `12345678901` becomes `123******01`.
///
/// Whitespace and the separators ` `, `-`, `.`, `/` are removed first, so the mask has the same
/// shape however the value was typed. The value is not validated. Values too short to hide
/// anything while keeping the visible parts are fully masked.
#[must_use]
pub fn mask_value(value: &str) -> String {
    mask_with(value, MaskStyle::default())
}

/// Masks a value with a custom [`MaskStyle`].
#[must_use]
pub fn mask_with(value: &str, style: MaskStyle) -> String {
    let compact = compact(value, &['-', '.', '/']);
    let chars: Vec<char> = compact.chars().collect();
    let length = chars.len();

    if length <= style.visible_start + style.visible_end {
        return std::iter::repeat_n(style.mask_char, length).collect();
    }

    chars
        .iter()
        .enumerate()
        .map(|(index, c)| {
            if index < style.visible_start || index >= length - style.visible_end {
                *c
            } else {
                style.mask_char
            }
        })
        .collect()
}
