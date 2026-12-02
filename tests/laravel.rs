//! The Laravel Rust integration: config section, provider, validation rule and template functions.
#![cfg(feature = "laravel")]

use laravel::prelude::*;
use laravel::testing::prelude::*;
use laravel_national_ids::{Kind, MaskConfig, NationalId, NationalIdsServiceProvider};
use serde_json::json;

#[laravel::input]
#[validate(anyone)]
struct Registration {
    #[validate(required, NationalId::new(Kind::TrTckn))]
    tckn: String,
    #[validate(NationalId::any_of([Kind::EsDni, Kind::EsNie]).message("Enter a valid Spanish DNI or NIE."))]
    spanish_id: Option<String>,
}

async fn register(Valid(form): Valid<Registration>) -> String {
    format!("Registered {}", Kind::TrTckn.mask(&form.tckn))
}

fn configure() -> laravel::foundation::ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(NationalIdsServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/register", register);
            });
        })
}

#[laravel::test]
async fn the_rule_accepts_valid_identifiers() {
    let app = configure().create();

    app.post("/api/register")
        .json(json!({"tckn": "100 000 001 46", "spanish_id": "x1234567l"}))
        .await
        .assert_ok()
        .assert_see("Registered 100******46");
}

#[laravel::test]
async fn the_rule_rejects_an_invalid_checksum_as_a_field_error() {
    let app = configure().create();

    let response = app.post("/api/register").json(json!({"tckn": "10000000145"})).await;
    response
        .assert_status(422)
        .assert_invalid_messages(&[("tckn", "must be a valid TC Kimlik No")]);

    assert!(
        !response.text().contains("10000000145"),
        "the value is not echoed in the message"
    );
}

#[laravel::test]
async fn blank_optional_values_are_skipped_and_required_still_applies() {
    let app = configure().create();

    app.post("/api/register")
        .json(json!({"tckn": "10000000146"}))
        .await
        .assert_ok();
    app.post("/api/register")
        .json(json!({"tckn": ""}))
        .await
        .assert_status(422)
        .assert_invalid(&["tckn"]);
}

#[laravel::test]
async fn any_of_and_custom_messages() {
    let app = configure().create();

    app.post("/api/register")
        .json(json!({"tckn": "10000000146", "spanish_id": "12345678A"}))
        .await
        .assert_status(422)
        .assert_invalid_messages(&[("spanish_id", "Enter a valid Spanish DNI or NIE.")]);
    app.post("/api/register")
        .json(json!({"tckn": "10000000146", "spanish_id": "12345678Z"}))
        .await
        .assert_ok();
}

#[laravel::test]
async fn the_config_section_reads_the_environment() {
    let app = configure()
        .with_envs([
            ("NATIONAL_IDS_MASK_VISIBLE_START", "1"),
            ("NATIONAL_IDS_MASK_VISIBLE_END", "4"),
            ("NATIONAL_IDS_MASK_CHAR", "#"),
        ])
        .create();

    let style = app.config().section::<MaskConfig>().style();

    assert_eq!((style.visible_start, style.visible_end, style.mask_char), (1, 4, '#'));
}

#[laravel::test]
async fn the_config_section_has_defaults() {
    let app = configure().create();
    let style = app.config().section::<MaskConfig>().style();

    assert_eq!((style.visible_start, style.visible_end, style.mask_char), (3, 2, '*'));
}

#[cfg(feature = "minijinja")]
#[laravel::test]
async fn templates_get_the_mask_and_format_functions() {
    let app = configure()
        .with_views(|views, _| {
            views.namespace("ids_tests", "tests/views");
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/ids", async || {
                    view("ids_tests::ids", data! { id => "10000000146", cpf => "11144477735" })
                });
            });
        })
        .create();

    app.get("/ids")
        .await
        .assert_ok()
        .assert_see("100******46")
        .assert_see("111.444.777-35");
}
