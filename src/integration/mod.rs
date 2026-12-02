//! The Laravel Rust integration, behind the `laravel` feature.
//!
//! Everything that touches the framework's API lives in this module so beta changes stay local.
//! The core ([`crate::Kind`], [`crate::mask`]) never depends on it.

mod config;
mod provider;
mod rule;
#[cfg(feature = "minijinja")]
mod templates;

pub use config::MaskConfig;
pub use provider::NationalIdsServiceProvider;
pub use rule::NationalId;
