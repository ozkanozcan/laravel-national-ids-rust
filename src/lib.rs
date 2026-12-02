//! National ID, tax ID and company registry number validation for
//! [Laravel Rust](https://laravel.com/rust).
//!
//! Offline only: every check is a format and checksum rule taken from the issuing authority's
//! published algorithm. Nothing is looked up, so a number that passes is *well formed*, not
//! *registered to anyone*.
//!
//! The crate has two layers:
//!
//! - The **core** does not depend on any framework and compiles with `--no-default-features`: one
//!   module per country ([`tr`], [`br`], [`es`] ...) with a submodule per identifier, each offering
//!   `compact`, `validate`, `is_valid`, `format` and, where the number encodes data, `parse`; and a
//!   generic API over the [`Kind`] enum ([`validate`], [`format`], [`mask`] ...).
//! - The **`laravel` feature** (on by default) adds [`NationalId`] (a validation rule), the
//!   [`NationalIdsServiceProvider`] and its config section.
//!
//! ```
//! use laravel_national_ids::{Kind, tr};
//!
//! assert!(tr::tckn::is_valid("100 000 001 46"));
//! assert_eq!(Kind::BrCpf.format("11144477735").unwrap(), "111.444.777-35");
//! assert_eq!(Kind::TrTckn.mask("10000000146"), "100******46");
//! ```
//!
//! # Privacy
//!
//! Identifiers are personal data. Errors never contain the value, `Debug` of [`Id`] and of the
//! decoded [`Info`] is masked, and [`Id`] has no `Display`. Do not log raw values; log
//! [`mask`]ed ones if you need a trace. Birth date and sex are exposed only by the identifiers that
//! encode them, through [`Kind::parse`] or the per-module `parse` functions.

mod util;

mod error;
mod info;
mod kind;
mod mask;

pub mod ar;
pub mod au;
pub mod be;
pub mod br;
pub mod ca;
pub mod cl;
pub mod de;
pub mod dk;
pub mod es;
pub mod fi;
pub mod fr;
pub mod gb;
pub mod in_;
pub mod it;
pub mod mx;
pub mod nl;
pub mod no;
pub mod pl;
pub mod pt;
pub mod se;
pub mod tr;
pub mod us;
pub mod za;

#[cfg(feature = "laravel")]
pub mod integration;

pub use error::{Error, Result};
pub use info::{BirthDate, Info, Sex};
pub use kind::{Id, Kind, UnknownKind, compact, format, is_valid, mask, parse, validate};
pub use mask::{MaskStyle, mask_value, mask_with};

#[cfg(feature = "laravel")]
pub use integration::{MaskConfig, NationalId, NationalIdsServiceProvider};
