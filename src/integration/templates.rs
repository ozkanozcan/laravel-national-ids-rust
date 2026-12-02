use ::laravel::container::Registrar;
use ::laravel::view::minijinja::{Error, ErrorKind};

use crate::kind::Kind;
use crate::mask::MaskStyle;

fn kind(code: &str) -> Result<Kind, Error> {
    code.parse::<Kind>()
        .map_err(|error| Error::new(ErrorKind::InvalidOperation, error.to_string()))
}

/// Registers `national_id_mask(kind, value)` and `national_id_format(kind, value)` for templates.
///
/// ```html
/// <p>{{ national_id_mask("tr_tckn", user.tckn) }}</p>   {# 100******46 #}
/// <p>{{ national_id_format("br_cpf", user.cpf) }}</p>   {# 111.444.777-35 #}
/// ```
///
/// `national_id_format` returns the value unchanged when it is not valid, so a template never
/// fails on bad stored data.
pub fn register(app: &mut Registrar, style: MaskStyle) {
    app.views().minijinja(move |environment| {
        environment.add_function("national_id_mask", move |code: String, value: String| {
            kind(&code).map(|kind| kind.mask_with(&value, style))
        });
        environment.add_function("national_id_format", |code: String, value: String| {
            kind(&code).map(|kind| kind.format(&value).unwrap_or(value))
        });
    });
}
