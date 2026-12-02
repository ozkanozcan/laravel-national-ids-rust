//! A registration form validated with the `NationalId` rule.
//!
//! ```shell
//! cargo run --example laravel
//! ```

use laravel::Application;
use laravel::prelude::*;
use laravel_national_ids::{Kind, NationalId, NationalIdsServiceProvider};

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

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(NationalIdsServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.api(|route| {
                route.post("/register", register);
            });
        })
        .create();

    app.boot().await?;
    println!("Application booted with national id validation.");

    Ok(())
}
