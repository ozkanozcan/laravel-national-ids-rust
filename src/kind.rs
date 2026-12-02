//! The enum of identifier kinds and the generic API built on it.

use std::fmt;
use std::str::FromStr;

use crate::error::Result;
use crate::info::Info;
use crate::mask::{MaskStyle, mask_with};
use crate::{ar, au, be, br, ca, cl, de, dk, es, fi, fr, gb, in_, it, mx, nl, no, pl, pt, se, tr, us, za};

macro_rules! kinds {
    ($($variant:ident => ($code:literal, $country:literal, $label:literal, $($module:ident)::+)),* $(,)?) => {
        /// An identifier type.
        ///
        /// Names follow `<country>_<identifier>`; see [`Kind::code`] and the [`FromStr`] impl.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[non_exhaustive]
        pub enum Kind {
            $(
                #[doc = $label]
                $variant,
            )*
        }

        impl Kind {
            /// Every supported kind.
            pub const ALL: &'static [Kind] = &[$(Kind::$variant),*];

            /// The stable snake case code, such as `tr_tckn`.
            #[must_use]
            pub const fn code(self) -> &'static str {
                match self { $(Kind::$variant => $code),* }
            }

            /// The ISO 3166-1 alpha-2 country code, such as `TR`.
            #[must_use]
            pub const fn country(self) -> &'static str {
                match self { $(Kind::$variant => $country),* }
            }

            /// A human readable label, such as `TC Kimlik No`.
            #[must_use]
            pub const fn label(self) -> &'static str {
                match self { $(Kind::$variant => $label),* }
            }

            /// Normalizes a value (strips whitespace and separators, upper-cases). Never fails.
            #[must_use]
            pub fn compact(self, value: &str) -> String {
                match self { $(Kind::$variant => $($module)::+::compact(value)),* }
            }

            fn validate_compact(self, value: &str) -> Result<String> {
                match self { $(Kind::$variant => $($module)::+::validate(value)),* }
            }

            fn format_valid(self, value: &str) -> Result<String> {
                match self { $(Kind::$variant => $($module)::+::format(value)),* }
            }
        }
    };
}

kinds! {
    TrTckn => ("tr_tckn", "TR", "TC Kimlik No", tr::tckn),
    TrVkn => ("tr_vkn", "TR", "Vergi Kimlik No", tr::vkn),
    BrCpf => ("br_cpf", "BR", "CPF", br::cpf),
    BrCnpj => ("br_cnpj", "BR", "CNPJ", br::cnpj),
    EsDni => ("es_dni", "ES", "DNI", es::dni),
    EsNie => ("es_nie", "ES", "NIE", es::nie),
    EsCif => ("es_cif", "ES", "CIF", es::cif),
    PtNif => ("pt_nif", "PT", "NIF", pt::nif),
    ItCodiceFiscale => ("it_codice_fiscale", "IT", "Codice Fiscale", it::codice_fiscale),
    ItPartitaIva => ("it_partita_iva", "IT", "Partita IVA", it::partita_iva),
    FrSiren => ("fr_siren", "FR", "SIREN", fr::siren),
    FrSiret => ("fr_siret", "FR", "SIRET", fr::siret),
    FrNir => ("fr_nir", "FR", "NIR", fr::nir),
    DeSteuerId => ("de_steuer_id", "DE", "Steuer-IdNr", de::steuer_id),
    NlBsn => ("nl_bsn", "NL", "BSN", nl::bsn),
    BeNationalNumber => ("be_national_number", "BE", "Rijksregisternummer", be::national_number),
    PlPesel => ("pl_pesel", "PL", "PESEL", pl::pesel),
    PlNip => ("pl_nip", "PL", "NIP", pl::nip),
    SePersonnummer => ("se_personnummer", "SE", "Personnummer", se::personnummer),
    DkCpr => ("dk_cpr", "DK", "CPR number", dk::cpr),
    FiHetu => ("fi_hetu", "FI", "Henkilötunnus", fi::hetu),
    NoFodselsnummer => ("no_fodselsnummer", "NO", "Fødselsnummer", no::fodselsnummer),
    GbNino => ("gb_nino", "GB", "National Insurance number", gb::nino),
    GbUtr => ("gb_utr", "GB", "Unique Taxpayer Reference", gb::utr),
    UsSsn => ("us_ssn", "US", "Social Security number", us::ssn),
    UsEin => ("us_ein", "US", "Employer Identification Number", us::ein),
    CaSin => ("ca_sin", "CA", "Social Insurance Number", ca::sin),
    AuTfn => ("au_tfn", "AU", "Tax File Number", au::tfn),
    AuAbn => ("au_abn", "AU", "Australian Business Number", au::abn),
    InPan => ("in_pan", "IN", "PAN", in_::pan),
    InAadhaar => ("in_aadhaar", "IN", "Aadhaar number", in_::aadhaar),
    MxRfc => ("mx_rfc", "MX", "RFC", mx::rfc),
    MxCurp => ("mx_curp", "MX", "CURP", mx::curp),
    ClRut => ("cl_rut", "CL", "RUT", cl::rut),
    ArCuit => ("ar_cuit", "AR", "CUIT", ar::cuit),
    ZaIdNumber => ("za_id_number", "ZA", "ID number", za::id_number),
}

impl Kind {
    /// Validates `value` and returns the checked identifier.
    ///
    /// # Errors
    ///
    /// The [`Error`] says why the value is not a valid identifier of this kind.
    pub fn validate(self, value: &str) -> Result<Id> {
        Ok(Id {
            kind: self,
            value: self.validate_compact(value)?,
        })
    }

    /// Whether `value` is a valid identifier of this kind.
    #[must_use]
    pub fn is_valid(self, value: &str) -> bool {
        self.validate_compact(value).is_ok()
    }

    /// Validates `value` and returns its canonical display form.
    ///
    /// # Errors
    ///
    /// Fails like [`validate`](Self::validate).
    pub fn format(self, value: &str) -> Result<String> {
        self.format_valid(value)
    }

    /// Validates `value` and decodes the data it encodes (birth date, sex, place code).
    ///
    /// Kinds that encode nothing return an empty [`Info`].
    ///
    /// # Errors
    ///
    /// Fails like [`validate`](Self::validate).
    pub fn parse(self, value: &str) -> Result<Info> {
        match self {
            Kind::ItCodiceFiscale => it::codice_fiscale::parse(value),
            Kind::FrNir => fr::nir::parse(value),
            Kind::BeNationalNumber => be::national_number::parse(value),
            Kind::PlPesel => pl::pesel::parse(value),
            Kind::SePersonnummer => se::personnummer::parse(value),
            Kind::DkCpr => dk::cpr::parse(value),
            Kind::FiHetu => fi::hetu::parse(value),
            Kind::NoFodselsnummer => no::fodselsnummer::parse(value),
            Kind::MxCurp => mx::curp::parse(value),
            Kind::ZaIdNumber => za::id_number::parse(value),
            _ => self.validate_compact(value).map(|_| Info::default()),
        }
    }

    /// Masks `value` for display with the default style (`123******01`), after normalizing it for
    /// this kind. The value is not validated.
    #[must_use]
    pub fn mask(self, value: &str) -> String {
        self.mask_with(value, MaskStyle::default())
    }

    /// Masks `value` with a custom style.
    #[must_use]
    pub fn mask_with(self, value: &str, style: MaskStyle) -> String {
        mask_with(&self.compact(value), style)
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// The error of [`Kind::from_str`] for an unknown kind code.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown national id kind `{0}`")]
pub struct UnknownKind(pub String);

impl FromStr for Kind {
    type Err = UnknownKind;

    /// Parses a code such as `tr_tckn` (case insensitive; `-` and `.` count as `_`).
    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        let wanted = value.trim().to_ascii_lowercase().replace(['-', '.'], "_");

        Kind::ALL
            .iter()
            .copied()
            .find(|kind| kind.code() == wanted)
            .ok_or_else(|| UnknownKind(value.to_owned()))
    }
}

/// A validated identifier.
///
/// `Id` keeps the compact form of a value that passed [`Kind::validate`]. It deliberately has **no
/// `Display` impl** and its `Debug` output is masked, so it cannot leak into logs by accident; get
/// the value with [`as_compact`](Self::as_compact) or [`formatted`](Self::formatted) when you mean
/// to.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Id {
    kind: Kind,
    value: String,
}

impl Id {
    /// The kind it was validated as.
    #[must_use]
    pub const fn kind(&self) -> Kind {
        self.kind
    }

    /// The compact (normalized) value.
    #[must_use]
    pub fn as_compact(&self) -> &str {
        &self.value
    }

    /// The canonical display form.
    #[must_use]
    pub fn formatted(&self) -> String {
        self.kind
            .format_valid(&self.value)
            .unwrap_or_else(|_| self.value.clone())
    }

    /// The masked form for display (`123******01`).
    #[must_use]
    pub fn masked(&self) -> String {
        self.kind.mask(&self.value)
    }

    /// The data encoded in the identifier (birth date, sex, place code), if any.
    #[must_use]
    pub fn info(&self) -> Info {
        self.kind.parse(&self.value).unwrap_or_default()
    }
}

impl fmt::Debug for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Id")
            .field("kind", &self.kind)
            .field("value", &self.masked())
            .finish()
    }
}

/// Validates `value` as `kind`. Shorthand for [`Kind::validate`].
///
/// # Errors
///
/// The [`Error`] says why the value is not valid.
pub fn validate(kind: Kind, value: &str) -> Result<Id> {
    kind.validate(value)
}

/// Whether `value` is a valid identifier of `kind`.
#[must_use]
pub fn is_valid(kind: Kind, value: &str) -> bool {
    kind.is_valid(value)
}

/// Normalizes `value` for `kind` without validating it.
#[must_use]
pub fn compact(kind: Kind, value: &str) -> String {
    kind.compact(value)
}

/// Validates `value` and returns its canonical display form.
///
/// # Errors
///
/// The [`Error`] says why the value is not valid.
pub fn format(kind: Kind, value: &str) -> Result<String> {
    kind.format(value)
}

/// Validates `value` and decodes the data it encodes.
///
/// # Errors
///
/// The [`Error`] says why the value is not valid.
pub fn parse(kind: Kind, value: &str) -> Result<Info> {
    kind.parse(value)
}

/// Masks `value` for display after normalizing it for `kind` (`123******01`).
#[must_use]
pub fn mask(kind: Kind, value: &str) -> String {
    kind.mask(value)
}
