//! Core API tests: vectors, round trips, checksum edge cases, parsing and privacy.

mod common;

use common::{INVALID_CHECKSUM, VALID};
use laravel_national_ids::{
    BirthDate, Error, Id, Info, Kind, MaskStyle, Sex, ar, au, be, br, ca, cl, de, dk, es, fi, fr, gb, in_, it,
    mask_value, mask_with, mx, nl, no, pl, pt, se, tr, us, za,
};

fn birth(info: &Info) -> BirthDate {
    info.birth_date().expect("birth date")
}

fn vectors(kind: Kind) -> impl Iterator<Item = &'static str> {
    VALID.iter().filter(move |(k, _)| *k == kind).map(|(_, value)| *value)
}

#[test]
fn every_kind_has_a_valid_vector_except_the_hand_tested_nino() {
    for kind in Kind::ALL {
        if *kind != Kind::GbNino {
            assert!(vectors(*kind).next().is_some(), "no vector for {kind}");
        }
    }
}

#[test]
fn valid_vectors_validate() {
    for (kind, value) in VALID {
        let id = kind
            .validate(value)
            .unwrap_or_else(|e| panic!("{kind} rejected a valid vector: {e}"));
        assert_eq!(id.kind(), *kind);
        assert!(kind.is_valid(value));
    }
}

#[test]
fn invalid_checksum_vectors_are_rejected_with_a_typed_error() {
    for (kind, value) in INVALID_CHECKSUM {
        let error = kind.validate(value).expect_err("must be rejected");
        assert!(
            matches!(
                error,
                Error::InvalidChecksum
                    | Error::InvalidDate
                    | Error::InvalidComponent(_)
                    | Error::InvalidCharacters
                    | Error::InvalidFormat(_)
            ),
            "{kind}: unexpected error {error:?}"
        );
    }
}

#[test]
fn format_round_trips_for_every_vector() {
    for (kind, value) in VALID {
        let formatted = kind.format(value).expect("format");
        let again = kind.validate(&formatted).expect("formatted value validates");
        assert_eq!(
            again.as_compact(),
            kind.validate(value).expect("valid").as_compact(),
            "{kind}"
        );
        assert_eq!(
            kind.format(&formatted).expect("format"),
            formatted,
            "{kind} is idempotent"
        );
        assert_eq!(kind.compact(&formatted), kind.compact(value), "{kind}");
    }
}

#[test]
fn lowercase_and_padding_are_normalized() {
    assert!(es::dni::is_valid("  12345678z "));
    assert!(br::cpf::is_valid("111.444.777-35"));
    assert!(br::cpf::is_valid(" 111 444 777 35 "));
}

#[test]
fn bad_input_never_panics_and_errors_are_specific() {
    for kind in Kind::ALL {
        for value in [
            "",
            "   ",
            "-",
            "é",
            "ÿÿÿÿÿÿÿÿÿÿÿ",
            "ÑÑÑÑÑÑÑÑÑÑÑÑ",
            "0",
            "999999999999999999999",
            "AAAAAAAAAAAAAAAA",
        ] {
            assert!(kind.validate(value).is_err(), "{kind} accepted {value:?}");
            let _ = kind.mask(value);
            let _ = kind.parse(value);
        }
    }
    assert_eq!(tr::tckn::validate(""), Err(Error::Empty));
    assert_eq!(
        tr::tckn::validate("123"),
        Err(Error::InvalidLength {
            found: 3,
            expected: "11"
        })
    );
    assert_eq!(tr::tckn::validate("1000000014A"), Err(Error::InvalidCharacters));
    assert_eq!(tr::tckn::validate("10000000145").unwrap_err().code(), "checksum");
    assert_eq!(tr::tckn::validate("00000000000").unwrap_err().code(), "format");
}

// --- Turkey ---

#[test]
fn turkey() {
    assert_eq!(tr::tckn::validate("10000000146").as_deref(), Ok("10000000146"));
    assert_eq!(tr::tckn::validate("10000000147"), Err(Error::InvalidChecksum)); // 11th digit
    assert_eq!(tr::tckn::validate("10000000156"), Err(Error::InvalidChecksum)); // 10th digit
    assert_eq!(
        tr::tckn::validate("01000000146"),
        Err(Error::InvalidFormat("must not start with 0"))
    );
    for value in vectors(Kind::TrVkn) {
        assert!(tr::vkn::is_valid(value));
        assert_eq!(
            tr::vkn::validate(&format!("{}{}", &value[..9], (value.as_bytes()[9] - b'0' + 1) % 10))
                .unwrap_err()
                .code(),
            "checksum"
        );
    }
}

// --- Brazil ---

#[test]
fn brazil_cpf() {
    assert_eq!(br::cpf::format("11144477735").as_deref(), Ok("111.444.777-35"));
    assert!(br::cpf::validate("111.444.777-36").is_err());
    for d in 0..10 {
        let repeated = d.to_string().repeat(11);
        assert_eq!(
            br::cpf::validate(&repeated),
            Err(Error::InvalidFormat("all digits are equal"))
        );
    }
}

#[test]
fn brazil_cnpj_numeric_and_alphanumeric() {
    assert_eq!(br::cnpj::format("11222333000181").as_deref(), Ok("11.222.333/0001-81"));
    assert!(!br::cnpj::is_alphanumeric("11.222.333/0001-81"));

    // The worked example of the Receita Federal's alphanumeric CNPJ documentation.
    assert_eq!(
        br::cnpj::validate("12.ABC.345/01DE-35").as_deref(),
        Ok("12ABC34501DE35")
    );
    assert!(br::cnpj::is_alphanumeric("12abc34501de35"));
    assert_eq!(br::cnpj::format("12ABC34501DE35").as_deref(), Ok("12.ABC.345/01DE-35"));
    assert_eq!(br::cnpj::validate("12ABC34501DE36"), Err(Error::InvalidChecksum));
    // The check digits are always digits.
    assert!(matches!(
        br::cnpj::validate("12ABC34501DEA5"),
        Err(Error::InvalidFormat(_))
    ));
    assert!(br::cnpj::validate("00000000000000").is_err());
    assert!(br::cnpj::validate("12ABC34501D!35").is_err());
}

// --- Spain, Portugal ---

#[test]
fn spain() {
    assert!(es::dni::is_valid("12345678Z"));
    assert!(!es::dni::is_valid("12345678A"));
    assert!(es::nie::is_valid("X1234567L"));
    assert!(!es::nie::is_valid("X1234567A"));
    assert!(!es::nie::is_valid("A1234567L"));
    assert!(es::cif::is_valid("A58818501"));
    assert!(!es::cif::is_valid("A58818502"));
    assert!(!es::cif::is_valid("O58818501"));
    assert!(es::validate_nif("12345678Z").is_ok());
    assert!(es::validate_nif("X1234567L").is_ok());
    assert!(es::validate_nif("A58818501").is_ok());
    assert!(es::validate_nif("K1234567L").is_ok());
    assert_eq!(es::validate_nif("K1234567A"), Err(Error::InvalidChecksum));
    assert!(
        !es::cif::is_valid("K1234567L"),
        "K, L, M are natural-person NIFs, not CIFs"
    );
}

#[test]
fn portugal() {
    for value in vectors(Kind::PtNif) {
        assert!(pt::nif::is_valid(&format!("PT {value}")));
        assert_eq!(pt::nif::format(value).expect("valid").len(), 11);
    }
    assert_eq!(
        pt::nif::validate("0123456789"),
        Err(Error::InvalidLength {
            found: 10,
            expected: "9"
        })
    );
    assert!(matches!(
        pt::nif::validate("012345678"),
        Err(Error::InvalidComponent(_))
    ));
    assert!(matches!(
        pt::nif::validate("412345678"),
        Err(Error::InvalidComponent(_))
    ));
}

// --- Italy ---

#[test]
fn italy_codice_fiscale() {
    let info = it::codice_fiscale::parse("RSSMRA85T10A562S").expect("valid");
    assert_eq!(info.sex(), Some(Sex::Male));
    let date = birth(&info);
    assert_eq!((date.year_in_century(), date.month(), date.day()), (85, 12, Some(10)));
    assert_eq!(date.year(), None);
    assert_eq!(info.place(), Some("A562"));

    // Female: day plus 40.
    let info = it::codice_fiscale::parse("rss mra 85t50 a562 w").expect("valid");
    assert_eq!(info.sex(), Some(Sex::Female));
    assert_eq!(birth(&info).day(), Some(10));

    // Omocodia: digits of the last block replaced by letters, check letter recomputed.
    assert!(it::codice_fiscale::is_valid("RSSMRA85T10A5SNT"));
    assert_eq!(
        it::codice_fiscale::parse("RSSMRA85T10A5SNT").expect("valid").place(),
        Some("A562")
    );

    assert_eq!(
        it::codice_fiscale::validate("RSSMRA85T10A562X"),
        Err(Error::InvalidChecksum)
    );
    assert!(matches!(
        it::codice_fiscale::validate("RSSMRA85F10A562S"),
        Err(Error::InvalidFormat(_))
    ));
    assert!(it::codice_fiscale::validate("RSSMRA85T10A562").is_err());
}

#[test]
fn italy_partita_iva_and_entity_codice_fiscale() {
    for value in vectors(Kind::ItPartitaIva) {
        assert!(it::partita_iva::is_valid(&format!("IT{value}")));
        assert!(it::codice_fiscale::is_valid(value), "entities use the numeric form");
        assert_eq!(it::codice_fiscale::parse(value).expect("valid"), Info::default());
    }
    assert!(matches!(
        it::partita_iva::validate("00000001234"),
        Err(Error::InvalidComponent(_))
    ));
}

// --- France ---

#[test]
fn france() {
    assert_eq!(fr::siren::format("732829320").as_deref(), Ok("732 829 320"));
    assert!(fr::siren::validate("732829321").is_err());
    assert!(fr::siret::is_valid("73282932000074"));
    assert_eq!(fr::siret::format("73282932000074").as_deref(), Ok("732 829 320 00074"));
    assert!(!fr::siret::is_valid("73282932000075"));
    assert!(fr::siren::validate("000000000").is_err());

    // La Poste: sum of digits is a multiple of 5 instead of Luhn.
    assert!(fr::siret::is_valid("35600000000001"));
    assert!(!fr::siret::is_valid("35600000000002"));
}

#[test]
fn france_nir() {
    assert_eq!(
        fr::nir::format("184127645108946").as_deref(),
        Ok("1 84 12 76 451 089 46")
    );
    let info = fr::nir::parse("1 84 12 76 451 089 46").expect("valid");
    assert_eq!(info.sex(), Some(Sex::Male));
    assert_eq!(birth(&info).day(), None);
    assert_eq!(birth(&info).month(), 12);
    assert_eq!(info.place(), Some("76"));

    // Corsica: 2A counts as 19 and 2B as 18 in the key.
    assert!(fr::nir::is_valid("184122A00407175"));
    assert!(fr::nir::is_valid("294062B12304593"));
    assert!(!fr::nir::is_valid("184122A00407176"));
    assert_eq!(fr::nir::validate("184127645108947"), Err(Error::InvalidChecksum));
    assert!(matches!(
        fr::nir::validate("984127645108946"),
        Err(Error::InvalidComponent(_))
    ));
}

// --- Germany, Netherlands, Belgium ---

#[test]
fn germany_steuer_id() {
    for value in vectors(Kind::DeSteuerId) {
        assert_eq!(de::steuer_id::format(value).expect("valid").matches(' ').count(), 3);
    }
    assert!(matches!(
        de::steuer_id::validate("01234567891"),
        Err(Error::InvalidFormat(_))
    ));
    // Two digits repeated.
    assert!(matches!(
        de::steuer_id::validate("11223456789"),
        Err(Error::InvalidFormat(_))
    ));
    // No repetition at all (ten distinct digits).
    assert!(matches!(
        de::steuer_id::validate("12345678901"),
        Err(Error::InvalidFormat(_))
    ));
    // Three identical digits in a row.
    assert!(matches!(
        de::steuer_id::validate("73251688803"),
        Err(Error::InvalidFormat(_))
    ));
}

#[test]
fn netherlands_bsn() {
    assert!(nl::bsn::is_valid("111222333"));
    assert_eq!(nl::bsn::format("111222333").as_deref(), Ok("111 222 333"));
    assert!(!nl::bsn::is_valid("111222334"));
    assert!(!nl::bsn::is_valid("000000000"));
    // Eight digits get an implied leading zero.
    assert_eq!(nl::bsn::validate("1000007").unwrap_err().code(), "length");
    assert_eq!(nl::bsn::validate("01000007").as_deref(), Ok("001000007"));
}

#[test]
fn belgium_national_number() {
    let info = be::national_number::parse("85.07.30-033.28").expect("valid");
    assert_eq!(info.sex(), Some(Sex::Male));
    let date = birth(&info);
    assert_eq!((date.year(), date.month(), date.day()), (Some(1985), 7, Some(30)));

    // Born in 2000 or later: the check number is computed with a leading 2.
    assert_eq!(
        birth(&be::national_number::parse("05013012388").expect("valid")).year(),
        Some(2005)
    );

    // Unknown day: no birth date. Bis number (month plus 20): no sex.
    assert_eq!(
        be::national_number::parse("85070003355").expect("valid").birth_date(),
        None
    );
    let info = be::national_number::parse("85253003357").expect("valid");
    assert_eq!(info.sex(), None);
    assert_eq!(birth(&info).month(), 5);

    assert_eq!(
        be::national_number::format("85073003328").as_deref(),
        Ok("85.07.30-033.28")
    );
    assert_eq!(
        be::national_number::validate("85073003329"),
        Err(Error::InvalidChecksum)
    );
    assert_eq!(be::national_number::validate("85133003328"), Err(Error::InvalidDate));
}

// --- Poland ---

#[test]
fn poland() {
    let info = pl::pesel::parse("44051401458").expect("valid");
    assert_eq!(info.sex(), Some(Sex::Male));
    let date = birth(&info);
    assert_eq!((date.year(), date.month(), date.day()), (Some(1944), 5, Some(14)));

    // Century encoded in the month: 2000s (+20), 2100s (+40).
    assert_eq!(
        birth(&pl::pesel::parse("02221401239").expect("valid")).year(),
        Some(2002)
    );
    assert_eq!(
        birth(&pl::pesel::parse("02411401227").expect("valid")).year(),
        Some(2102)
    );
    assert_eq!(
        birth(&pl::pesel::parse("99123101295").expect("valid")).year(),
        Some(1999)
    );
    assert_eq!(pl::pesel::validate("44051401459"), Err(Error::InvalidChecksum));
    assert_eq!(pl::pesel::validate("44131401458"), Err(Error::InvalidDate));

    for value in vectors(Kind::PlNip) {
        let formatted = pl::nip::format(value).expect("valid");
        assert_eq!(formatted.matches('-').count(), 3);
        assert!(pl::nip::is_valid(&format!("PL{formatted}")));
    }
}

// --- Nordics ---

#[test]
fn sweden() {
    let info = se::personnummer::parse("811218-9876").expect("valid");
    assert_eq!(info.sex(), Some(Sex::Male));
    let date = birth(&info);
    assert_eq!(
        (date.year(), date.year_in_century(), date.month(), date.day()),
        (None, 81, 12, Some(18))
    );
    assert_eq!(
        birth(&se::personnummer::parse("19811218-9876").expect("valid")).year(),
        Some(1981)
    );
    assert_eq!(se::personnummer::format("198112189876").as_deref(), Ok("19811218-9876"));
    assert_eq!(se::personnummer::format("8112189876").as_deref(), Ok("811218-9876"));
    assert!(se::personnummer::is_valid("811218+9876"));
    assert_eq!(se::personnummer::validate("811218-9877"), Err(Error::InvalidChecksum));
    assert!(se::personnummer::validate("811318-9876").is_err());

    // Coordination number: day plus 60, no sex.
    let info = se::personnummer::parse("8504711238").expect("valid");
    assert_eq!(info.sex(), None);
    assert_eq!(birth(&info).day(), Some(11));
}

#[test]
fn denmark_is_format_only() {
    assert!(dk::cpr::is_valid("010190-1234"), "no checksum is required");
    assert!(dk::cpr::is_valid("0101901234"));
    assert!(!dk::cpr::modulus11_matches("010190-1234"));
    assert!((0..10).any(|last| dk::cpr::modulus11_matches(&format!("010190123{last}"))));
    assert!(dk::cpr::validate("3201901234").is_err());
    assert!(dk::cpr::validate("3002001234").is_err());
    assert_eq!(dk::cpr::format("0101901234").as_deref(), Ok("010190-1234"));

    // Century from the first sequence digit.
    assert_eq!(birth(&dk::cpr::parse("0101001234").expect("valid")).year(), Some(1900));
    assert_eq!(birth(&dk::cpr::parse("0101004234").expect("valid")).year(), Some(2000));
    assert_eq!(birth(&dk::cpr::parse("0101505234").expect("valid")).year(), Some(2050));
    assert_eq!(birth(&dk::cpr::parse("0101995234").expect("valid")).year(), Some(1899));
    assert_eq!(dk::cpr::parse("0101001234").expect("valid").sex(), Some(Sex::Female));
}

#[test]
fn finland() {
    for (value, year) in [
        ("010594-123W", 1994),
        ("010501A0020", 2001),
        ("010594+0020", 1894),
        ("010594Y0020", 1994),
    ] {
        assert_eq!(
            birth(&fi::hetu::parse(value).expect(value)).year(),
            Some(year),
            "{value}"
        );
    }
    assert_eq!(fi::hetu::parse("010594-123W").expect("valid").sex(), Some(Sex::Male));
    assert_eq!(fi::hetu::parse("010501A0020").expect("valid").sex(), Some(Sex::Female));
    assert_eq!(fi::hetu::validate("010594-123X"), Err(Error::InvalidChecksum));
    assert_eq!(
        fi::hetu::validate("010594G123W"),
        Err(Error::InvalidComponent("century sign"))
    );
    assert!(fi::hetu::validate("310294-123W").is_err());
    assert!(fi::hetu::validate("010594-001W").is_err()); // individual number below 002
    assert!(fi::hetu::validate("010594-900W").is_err()); // test range
}

#[test]
fn norway() {
    // D-number (day plus 40) and individual numbers selecting the century.
    for (value, year) in [
        ("41019012393", 1990),
        ("01010012356", 1900),
        ("01010050053", 2000),
        ("01015099972", 1950),
        ("01017050121", 1870),
    ] {
        let info = no::fodselsnummer::parse(value).expect(value);
        assert_eq!(birth(&info).year(), Some(year), "{value}");
        assert_eq!(birth(&info).day(), Some(1), "{value}");
    }
    assert_eq!(
        no::fodselsnummer::parse("01010012356").expect("valid").sex(),
        Some(Sex::Male)
    );
    assert_eq!(no::fodselsnummer::validate("01010012357"), Err(Error::InvalidChecksum));
    assert_eq!(no::fodselsnummer::validate("01159012308"), Err(Error::InvalidDate)); // month 15
    // A k1 result of 10 is never valid (individual number 501 with this date).
    assert_eq!(no::fodselsnummer::validate("01016050100"), Err(Error::InvalidChecksum));
}

// --- UK, US, Canada ---

#[test]
fn united_kingdom() {
    assert_eq!(gb::nino::format("ab123456c").as_deref(), Ok("AB 12 34 56 C"));
    assert!(gb::nino::is_valid("AB 12 34 56 C"));
    for bad in [
        "DA123456C",
        "AI123456C",
        "AO123456C",
        "BG123456A",
        "GB123456A",
        "NK123456A",
        "KN123456A",
        "TN123456A",
        "NT123456A",
        "ZZ123456A",
        "AB123456E",
        "AB12345C",
        "AB1234567",
    ] {
        assert!(!gb::nino::is_valid(bad), "{bad}");
    }
    assert_eq!(gb::utr::format("1234567890").as_deref(), Ok("12345 67890"));
    assert!(gb::utr::is_valid("12345 67890K"));
    assert!(!gb::utr::is_valid("0000000000"));
    assert!(!gb::utr::is_valid("123456789"));
    for value in vectors(Kind::GbUtr) {
        assert!(gb::utr::checksum_matches(value));
        let bumped = format!("{}{}", (value.as_bytes()[0] - b'0' + 1) % 10, &value[1..]);
        assert!(
            gb::utr::is_valid(&bumped),
            "the format check does not look at the check digit"
        );
        assert!(!gb::utr::checksum_matches(&bumped));
    }
}

#[test]
fn united_states() {
    assert_eq!(us::ssn::format("123456789").as_deref(), Ok("123-45-6789"));
    for bad in [
        "000-12-3456",
        "666-12-3456",
        "900-12-3456",
        "999-12-3456",
        "123-00-4567",
        "123-45-0000",
        "12345678",
    ] {
        assert!(!us::ssn::is_valid(bad), "{bad}");
    }
    assert!(us::ssn::is_valid("899-99-9999"));

    assert_eq!(us::ein::format("123456789").as_deref(), Ok("12-3456789"));
    assert!(us::ein::is_valid("04-1234567"));
    for bad in [
        "07-1234567",
        "00-1234567",
        "09-1234567",
        "17-1234567",
        "28-1234567",
        "49-1234567",
        "69-1234567",
        "78-1234567",
        "89-1234567",
        "96-1234567",
        "97-1234567",
    ] {
        assert!(
            matches!(us::ein::validate(bad), Err(Error::InvalidComponent("prefix"))),
            "{bad}"
        );
    }
}

#[test]
fn canada_sin() {
    for value in vectors(Kind::CaSin) {
        let formatted = ca::sin::format(value).expect("valid");
        assert_eq!(formatted.matches(' ').count(), 2);
        assert!(ca::sin::is_valid(&formatted));
    }
    assert!(!ca::sin::is_valid("046 454 286"), "first digit 0 is not issued");
    assert!(matches!(
        ca::sin::validate("000000000"),
        Err(Error::InvalidComponent(_))
    ));
}

// --- Australia, India ---

#[test]
fn australia() {
    assert!(au::tfn::is_valid("123 456 782"));
    assert_eq!(au::tfn::format("123456782").as_deref(), Ok("123 456 782"));
    assert!(!au::tfn::is_valid("123 456 783"));
    assert!(!au::tfn::is_valid("000000000"));
    assert!(au::abn::is_valid("51 824 753 556"));
    assert_eq!(au::abn::format("51824753556").as_deref(), Ok("51 824 753 556"));
    assert!(au::abn::is_valid("AU51824753556"));
    assert!(!au::abn::is_valid("51 824 753 557"));
    assert!(!au::abn::is_valid("01 824 753 556"));
}

#[test]
fn india() {
    assert!(in_::pan::is_valid("ABCPE1234F"));
    assert!(!in_::pan::is_valid("ABCZE1234F"), "unknown holder type");
    assert!(!in_::pan::is_valid("ABCPE0000F"), "serial 0000");
    assert!(!in_::pan::is_valid("ABCPE12345"));
    for value in vectors(Kind::InAadhaar) {
        assert!(in_::aadhaar::is_valid(&in_::aadhaar::format(value).expect("valid")));
        assert!(value.as_bytes()[0] >= b'2');
    }
    assert!(matches!(
        in_::aadhaar::validate("134123412346"),
        Err(Error::InvalidComponent("first digit"))
    ));
}

// --- Latin America, South Africa ---

#[test]
fn mexico() {
    for value in vectors(Kind::MxRfc) {
        assert!(mx::rfc::validate_strict(value).is_ok());
        let mut wrong = value.to_string();
        wrong.pop();
        wrong.push(if value.ends_with('1') { '2' } else { '1' });
        assert!(
            mx::rfc::validate(&wrong).is_ok(),
            "lenient validation skips the check char"
        );
        assert_eq!(mx::rfc::validate_strict(&wrong), Err(Error::InvalidChecksum));
    }
    assert!(mx::rfc::validate("XAXX010101000").is_ok());
    assert!(mx::rfc::validate("ÑAX010101AB0").is_ok(), "Ñ is a valid name letter");
    assert!(mx::rfc::validate("XAXX011301000").is_err());
    assert!(mx::rfc::validate("XAX0101010").is_err());

    for value in vectors(Kind::MxCurp) {
        let info = mx::curp::parse(value).expect("valid");
        assert!(info.birth_date().is_some());
        assert!(info.place().is_some());
    }
    assert!(mx::curp::validate("AAAA000101HXXAAA00").is_err());
}

#[test]
fn chile_rut() {
    for value in vectors(Kind::ClRut) {
        let formatted = cl::rut::format(value).expect("valid");
        assert!(formatted.contains('-'));
        assert!(cl::rut::is_valid(&formatted));
        assert_eq!(cl::rut::compact(&formatted), cl::rut::compact(value));
    }
    assert!(cl::rut::validate("00000000-0").is_err());
}

#[test]
fn argentina_cuit() {
    for value in vectors(Kind::ArCuit) {
        assert_eq!(ar::cuit::format(value).expect("valid").matches('-').count(), 2);
    }
    assert!(matches!(
        ar::cuit::validate("10123456789"),
        Err(Error::InvalidComponent("type prefix"))
    ));
    // A remainder of 1 gives check digit 9, a remainder of 0 gives 0.
    assert!(ar::cuit::is_valid("30-10000008-9"));
    assert!(ar::cuit::is_valid("20-10000013-0"));
    assert!(!ar::cuit::is_valid("30-10000008-8"));
}

#[test]
fn south_africa() {
    for value in vectors(Kind::ZaIdNumber) {
        let info = za::id_number::parse(value).expect("valid");
        assert!(info.sex().is_some());
        assert_eq!(birth(&info).year(), None);
    }
    assert!(za::id_number::validate("8013015009087").is_err());
}

// --- Generic API, privacy and masking ---

#[test]
fn kind_codes_round_trip_and_parse() {
    for kind in Kind::ALL {
        assert_eq!(kind.code().parse::<Kind>(), Ok(*kind));
        assert_eq!(kind.code().to_uppercase().replace('_', "-").parse::<Kind>(), Ok(*kind));
        assert_eq!(kind.to_string(), kind.code());
        assert_eq!(kind.country().len(), 2);
    }
    assert!("nope".parse::<Kind>().is_err());
    assert_eq!(Kind::ALL.len(), 36);
}

#[test]
fn masking() {
    assert_eq!(mask_value("12345678901"), "123******01");
    assert_eq!(Kind::TrTckn.mask("100 000 001 46"), "100******46");
    assert_eq!(Kind::BrCpf.mask("111.444.777-35"), "111******35");
    assert_eq!(mask_value("12345"), "*****");
    assert_eq!(mask_value(""), "");
    let style = MaskStyle {
        visible_start: 0,
        visible_end: 4,
        mask_char: '#',
    };
    assert_eq!(mask_with("12345678901", style), "#######8901");
}

#[test]
fn debug_output_never_contains_the_value() {
    let id: Id = Kind::TrTckn.validate("10000000146").expect("valid");
    let debug = format!("{id:?}");
    assert!(!debug.contains("10000000146"), "{debug}");
    assert!(debug.contains("100******46"));
    assert_eq!(id.masked(), "100******46");
    assert_eq!(id.formatted(), "10000000146");
    assert!(id.info().is_empty());

    let info = Kind::PlPesel.parse("44051401458").expect("valid");
    let debug = format!("{info:?} {:?}", info.birth_date());
    assert!(
        !debug.contains("1944") && !debug.contains("44") && !debug.contains("Male"),
        "{debug}"
    );
}

#[test]
fn errors_do_not_contain_the_value() {
    let message = Kind::TrTckn.validate("10000000145").unwrap_err().to_string();
    assert!(!message.contains("10000000145"));
    let message = Kind::TrTckn.validate("1234567").unwrap_err().to_string();
    assert!(!message.contains("1234567"));
}
