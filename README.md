# laravel-national-ids

> Part of **OzSuite**, open-source packages for Laravel Rust by Özkan Özcan. A community package, not an official Laravel package. See [all OzSuite packages](https://github.com/ozkanozcan/laravel-rust-packages).

National ID, tax ID and company registry number validation for [Laravel Rust](https://laravel.com/rust): 36
identifiers from 22 countries, checked offline (format and checksum only), with normalization, formatting, typed
errors, a validation rule and a masking helper. It is the Rust counterpart of
[`laravellegends/pt-br-validator`](https://github.com/LaravelLegends/pt-br-validator) and
[`davidepastore/codice-fiscale`](https://github.com/davidepastore/codice-fiscale), in the spirit of Python's
[`python-stdnum`](https://github.com/arthurdejong/python-stdnum).

> **Beta notice.** Laravel Rust (`laravel-rust` 0.1.x and 0.2.x) is pre-1.0 and its API may change. All framework code lives in
> the `integration` module behind the `laravel` feature, so a framework change only touches that layer. The
> validators do not depend on the framework.

A number that passes is *well formed*. It is not proof that the number exists or belongs to anyone: nothing is looked
up. Where an authority publishes no checksum (US SSN, UK NINO, Danish CPR and so on) only the format rules are checked,
and each module documents what it does and does not verify.

## Installation

```shell
cargo add laravel-national-ids
```

Without the framework:

```shell
cargo add laravel-national-ids --no-default-features
```

## Supported identifiers

| Country | Kinds |
| --- | --- |
| TR | `TrTckn` (TC Kimlik No), `TrVkn` (Vergi Kimlik No) |
| BR | `BrCpf`, `BrCnpj` (numeric and the alphanumeric CNPJ issued from July 2026) |
| ES | `EsDni`, `EsNie`, `EsCif` (and `es::validate_nif`) |
| PT / IT | `PtNif`; `ItCodiceFiscale` (omocodia, entity form), `ItPartitaIva` |
| FR | `FrSiren`, `FrSiret`, `FrNir` (with key, Corsica) |
| DE / NL / BE | `DeSteuerId`; `NlBsn`; `BeNationalNumber` |
| PL | `PlPesel`, `PlNip` |
| SE / DK / FI / NO | `SePersonnummer`; `DkCpr` (format only, see below); `FiHetu`; `NoFodselsnummer` |
| GB | `GbNino`, `GbUtr` (format only) |
| US / CA | `UsSsn`, `UsEin`; `CaSin` |
| AU / IN | `AuTfn`, `AuAbn`; `InPan`, `InAadhaar` |
| MX / CL / AR / ZA | `MxRfc`, `MxCurp`; `ClRut`; `ArCuit`; `ZaIdNumber` |

The algorithm and official source of each one is in [`data/SOURCES.md`](data/SOURCES.md).

## Usage without the framework

```rust
use laravel_national_ids::{Error, Kind, br, tr};

// Per-country modules: compact, validate, is_valid, format (and parse where data is encoded).
assert!(tr::tckn::is_valid("100 000 001 46"));
assert_eq!(br::cpf::format("11144477735")?, "111.444.777-35");
assert!(br::cnpj::is_valid("12.ABC.345/01DE-35")); // alphanumeric CNPJ

// The generic API over the `Kind` enum.
let id = Kind::TrTckn.validate("10000000146")?;
assert_eq!(id.masked(), "100******46");
assert!(matches!(Kind::TrTckn.validate("10000000145"), Err(Error::InvalidChecksum)));

// "tr_tckn" style codes parse into kinds, handy for configuration and APIs.
let kind: Kind = "br_cpf".parse()?;
```

`Error` says why a value failed (`Empty`, `InvalidLength`, `InvalidCharacters`, `InvalidFormat`, `InvalidComponent`,
`InvalidDate`, `InvalidChecksum`) and has a stable `code()`.

## Laravel

Add the provider (it registers the mask settings and the template functions) in `src/app.rs`:

```rust
use laravel::Application;
use laravel_national_ids::NationalIdsServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(NationalIdsServiceProvider);
})
```

Use the rule like any custom validation rule. It skips blank values, so add `required` when the field is mandatory:

```rust
use laravel_national_ids::{Kind, NationalId};

#[laravel::input]
#[validate(anyone)]
struct Registration {
    #[validate(required, NationalId::new(Kind::TrTckn))]
    tckn: String,
    #[validate(NationalId::any_of([Kind::EsDni, Kind::EsNie]).message("Enter a valid DNI or NIE."))]
    spanish_id: Option<String>,
}
```

In templates (`minijinja` feature): `{{ national_id_mask("tr_tckn", user.tckn) }}` gives `100******46` and
`{{ national_id_format("br_cpf", user.cpf) }}` gives `111.444.777-35`.

### Configuration

| Variable | Default | Meaning |
| --- | --- | --- |
| `NATIONAL_IDS_MASK_VISIBLE_START` | `3` | Characters kept visible at the start. |
| `NATIONAL_IDS_MASK_VISIBLE_END` | `2` | Characters kept visible at the end. |
| `NATIONAL_IDS_MASK_CHAR` | `*` | Replacement character. |

## Encoded data and privacy

Identifiers are personal data. The crate is built to avoid leaking them:

- Errors never contain the value, only lengths and fixed descriptions.
- `Id` (a validated value) has no `Display` and a masked `Debug`; so do `Info` and `BirthDate`.
- `Kind::parse` (and the `parse` function of each module) decodes birth date, sex and a place code only for the
  identifiers that encode them: Codice Fiscale, NIR, Belgian number, PESEL, personnummer, CPR, henkilötunnus,
  fødselsnummer, CURP and the South African ID. The TC Kimlik No, Steuer-IdNr, BSN, Aadhaar and the other identifiers
  encode nothing, and the SSN area is not a state any more.
- Many identifiers carry two year digits only. `BirthDate::year()` is `Some` only when the identifier determines the
  century; otherwise use `year_in_century()`. No clock is used, so future dates are not rejected.
- Do not log raw values. Log `mask()`ed ones when you need a trace.

### Why the Danish CPR has no checksum

Since 1 October 2007 the CPR office issues numbers that fail the old modulo 11 rule because the supply of valid ones
ran out, so a checksum would reject real people. `dk::cpr::validate` checks length, the real calendar date and the
structure. `dk::cpr::modulus11_matches` is there for information only.

## Feature flags

| Feature | Default | Adds |
| --- | --- | --- |
| `laravel` | yes | `NationalId` rule, `NationalIdsServiceProvider`, `MaskConfig`. |
| `minijinja` | yes | `national_id_mask()` and `national_id_format()` template functions. |

## Testing

```shell
cargo test
cargo test --no-default-features
```

The test vectors are synthetic: generated with the published algorithms and cross-checked against an independent
implementation, never real people's or companies' numbers.

## OzSuite packages

OzSuite is a family of open-source packages for Laravel Rust, maintained by Özkan Özcan. The full, up-to-date list lives at [ozkanozcan/laravel-rust-packages](https://github.com/ozkanozcan/laravel-rust-packages).

## Support and custom work

This package is built and maintained by [Özkan Özcan](https://ozkanozcan.com). See it running in the
[live demo](https://rustdemo.ozkanozcan.com).

Need a fix sooner, a custom feature, a port of another Laravel package, or a project moved to Laravel Rust?
[Hire me](https://ozkanozcan.com/laravel-rust/?utm_source=github&utm_medium=readme&utm_campaign=laravel-national-ids-rust): I reply within one working day.

## License

MIT. See [LICENSE](LICENSE).
