# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows
[Semantic Versioning](https://semver.org/) (0.x releases may change the API between minor versions).

## [0.1.4] - 2026-12-25

### Changed

- Accept Laravel Rust 0.5 as well as 0.1 to 0.4 (`laravel-rust = ">=0.1, <0.6"`). No code changes; the package builds
  and its tests pass on 0.5.

## [0.1.3] - 2026-12-18

### Changed

- The `laravel` feature now accepts Laravel Rust 0.4 as well as 0.1 to 0.3 (`laravel-rust = ">=0.1, <0.5"`). No
  code changes; the package builds and its tests pass on 0.4.

## [0.1.2] - 2026-12-09

### Changed

- The `laravel` feature now accepts Laravel Rust 0.3 as well as 0.1 and 0.2 (`laravel-rust = ">=0.1, <0.4"`). No
  code changes; the package builds and its tests pass on 0.3.

## [0.1.1] - 2026-12-05

### Changed

- The `laravel` feature now accepts Laravel Rust 0.2 as well as 0.1 (`laravel-rust = ">=0.1, <0.3"`). No code
  changes; the package builds and its tests pass on both lines.

## [0.1.0] - 2026-12-02

First release, the Laravel Rust counterpart of `laravellegends/pt-br-validator` and, in spirit, of
`python-stdnum` and `davidepastore/codice-fiscale`.

### Added

- Offline validation, normalization (`compact`), formatting and typed errors for 36 identifiers:
  TR (TCKN, VKN), BR (CPF, CNPJ with the alphanumeric format of 2026), ES (DNI, NIE, CIF), PT (NIF),
  IT (Codice Fiscale, Partita IVA), FR (SIREN, SIRET, NIR), DE (Steuer-IdNr), NL (BSN), BE (national
  number), PL (PESEL, NIP), SE (personnummer), DK (CPR, format only), FI (henkilötunnus), NO
  (fødselsnummer), GB (NINO, UTR, format only), US (SSN, EIN), CA (SIN), AU (TFN, ABN), IN (PAN,
  Aadhaar), MX (RFC, CURP), CL (RUT), AR (CUIT), ZA (ID number).
- Per-country modules and a generic API over the `Kind` enum: `validate`, `is_valid`, `compact`,
  `format`, `parse` and `mask`.
- `parse` for identifiers that encode data (birth date, sex, place code), with masked `Debug` output.
- `laravel` feature (default): `NationalId` validation rule, `NationalIdsServiceProvider`,
  `MaskConfig` (`NATIONAL_IDS_MASK_*`) and, with `minijinja`, the `national_id_mask()` and
  `national_id_format()` template functions.
- `data/SOURCES.md` with the specification of every identifier.

Examples are in [`examples/`](examples).
