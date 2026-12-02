use ::laravel::config::Section;

use crate::mask::MaskStyle;

/// The `mask` configuration section: how much of an identifier stays visible when masked for
/// display (`config/mask.php`). Read from the environment.
///
/// Override single fields in `src/app.rs` with `config.section_mut::<MaskConfig>().visible_end = 4`.
#[derive(Debug, Clone, Section)]
pub struct MaskConfig {
    /// Characters kept visible at the start.
    #[env("NATIONAL_IDS_MASK_VISIBLE_START", default = 3)]
    pub visible_start: usize,
    /// Characters kept visible at the end.
    #[env("NATIONAL_IDS_MASK_VISIBLE_END", default = 2)]
    pub visible_end: usize,
    /// The replacement character (the first character of the value is used).
    #[env("NATIONAL_IDS_MASK_CHAR", default = "*")]
    pub mask_char: String,
}

impl MaskConfig {
    /// The framework-independent masking style for this section.
    #[must_use]
    pub fn style(&self) -> MaskStyle {
        MaskStyle {
            visible_start: self.visible_start,
            visible_end: self.visible_end,
            mask_char: self.mask_char.chars().next().unwrap_or('*'),
        }
    }
}
