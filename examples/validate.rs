//! Validates, formats and masks identifiers without the framework.
//!
//! ```shell
//! cargo run --example validate --no-default-features
//! ```

use laravel_national_ids::{Kind, br, mask, tr};

fn main() {
    // Per-country modules.
    println!("TCKN valid: {}", tr::tckn::is_valid("100 000 001 46"));
    println!(
        "CNPJ (alphanumeric) valid: {}",
        br::cnpj::is_valid("12.ABC.345/01DE-35")
    );

    // The generic API with the `Kind` enum.
    for (kind, value) in [
        (Kind::BrCpf, "11144477735"),
        (Kind::EsDni, "12345678Z"),
        (Kind::DeSteuerId, "12345678900"),
        (Kind::PlPesel, "44051401458"),
    ] {
        match kind.validate(value) {
            Ok(id) => println!("{kind}: {} ({:?})", id.formatted(), id),
            Err(error) => println!("{kind}: rejected ({}) {}", error.code(), mask(kind, value)),
        }
    }

    // Decoded data is personal data: it is only exposed where the identifier encodes it.
    if let Ok(info) = Kind::PlPesel.parse("44051401458") {
        println!(
            "PESEL sex: {:?}, birth year: {:?}",
            info.sex(),
            info.birth_date().and_then(|date| date.year())
        );
    }
}
