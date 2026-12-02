use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;
use stdnum_centroamerica::laravel::StdNum;
use stdnum_centroamerica::{Document, ValidationError, gt, ni};

#[laravel::input]
#[validate(anyone)]
pub struct StoreRegistration {
    #[validate(
        required.message("Escriba la cédula."),
        StdNum::document(ni::Cedula { strict_letter: true, ..Default::default() }),
        label = "cédula"
    )]
    pub cedula: String,
    #[validate(
        StdNum::new("ni.ruc").message_for(ValidationError::Component, "El RUC no puede iniciar con cuatro ceros."),
        label = "RUC"
    )]
    pub ruc: Option<String>,
    #[validate(StdNum::new("gt.nit"), label = "NIT")]
    pub nit: Option<String>,
}

pub async fn create() -> Page {
    inertia::render("Registrations/Create", props! {})
}

pub async fn store(Valid(form): Valid<StoreRegistration>) -> laravel::Result<Redirect> {
    inertia::flash(
        "registration",
        json!({
            "cedula": ni::Cedula::default().format(&form.cedula),
            "ruc": form.ruc.map(|ruc| ni::Ruc::default().format(&ruc)),
            "nit": form.nit.map(|nit| gt::Nit.format(&nit)),
        }),
    )?;

    Ok(redirect!(create))
}
