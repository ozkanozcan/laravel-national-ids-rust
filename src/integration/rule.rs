use ::laravel::validation::{Field, RuleError, ValidationRule};

use crate::kind::Kind;

/// The validation rule: the field's value must be a valid identifier of one of the given kinds.
///
/// Blank values are skipped like any non-implicit rule, so combine it with `required` when the
/// field is mandatory:
///
/// ```ignore
/// #[laravel::input]
/// #[validate(anyone)]
/// pub struct Registration {
///     #[validate(required, NationalId::new(Kind::TrTckn))]
///     tckn: String,
///     #[validate(NationalId::any_of([Kind::EsDni, Kind::EsNie]))]
///     spanish_id: Option<String>,
/// }
/// ```
///
/// A failure is a field error ("The tckn field must be a valid TC Kimlik No."); replace the
/// message like any rule's with `NationalId::new(..).message("...")`. The submitted value is never
/// part of the message.
#[derive(Debug, Clone)]
pub struct NationalId {
    kinds: Vec<Kind>,
}

impl NationalId {
    /// The rule for one identifier kind.
    #[must_use]
    pub fn new(kind: Kind) -> Self {
        Self { kinds: vec![kind] }
    }

    /// The rule accepting a value that is valid for at least one of the kinds, such as a DNI or a
    /// NIE.
    #[must_use]
    pub fn any_of(kinds: impl IntoIterator<Item = Kind>) -> Self {
        Self {
            kinds: kinds.into_iter().collect(),
        }
    }

    fn label(&self) -> String {
        self.kinds
            .iter()
            .map(|kind| kind.label())
            .collect::<Vec<_>>()
            .join(" or ")
    }
}

impl ValidationRule for NationalId {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let value = field.value.and_then(|value| value.as_str()).unwrap_or_default();

        if self.kinds.iter().any(|kind| kind.is_valid(value)) {
            Ok(())
        } else {
            Err(field.reject(format!("The :attribute field must be a valid {}.", self.label())))
        }
    }
}
