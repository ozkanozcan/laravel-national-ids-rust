use ::laravel::config::{Config, Env};
use ::laravel::container::Registrar;
use ::laravel::foundation::ServiceProvider;

use crate::integration::config::MaskConfig;

/// Registers the `mask` config section (`NATIONAL_IDS_MASK_*`) and, with the `minijinja` feature,
/// the `national_id_mask()` and `national_id_format()` template functions.
///
/// ```ignore
/// Application::configure().with_providers(|providers| {
///     providers.add(laravel_national_ids::NationalIdsServiceProvider);
/// })
/// ```
///
/// The validation rule [`NationalId`](crate::NationalId) needs no registration.
#[derive(Debug, Clone, Copy, Default)]
pub struct NationalIdsServiceProvider;

impl ServiceProvider for NationalIdsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        #[cfg(feature = "minijinja")]
        {
            let style = app.config().section::<MaskConfig>().style();
            crate::integration::templates::register(app, style);
        }
        #[cfg(not(feature = "minijinja"))]
        let _ = app.config().section::<MaskConfig>();

        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
