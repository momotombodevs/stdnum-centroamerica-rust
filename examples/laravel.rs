use laravel::validation::{Validate, ValidationError};
use stdnum_centroamerica::laravel::StdNum;

#[laravel::input]
#[validate(anyone)]
struct Registro {
    #[validate(required, StdNum::new("ni.cedula"), label = "cédula")]
    cedula: String,
    #[validate(required, StdNum::new("ni.ruc"), label = "RUC")]
    ruc: String,
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let registro = Registro {
        cedula: "001-310290-0001N".into(),
        ruc: "J0310000000001".into(),
    };

    match registro.validate().await {
        Ok(()) => println!("Registro válido"),
        Err(ValidationError::Invalid(errors)) => println!("{:#?}", errors.errors()),
        Err(ValidationError::Failed(error)) => eprintln!("{error}"),
    }
}
