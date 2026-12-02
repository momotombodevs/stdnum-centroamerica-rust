use laravel::validation::{Rule, Rules, Validate, ValidationError as Failure};
use serde_json::{Value, json};
use stdnum_centroamerica::laravel::StdNum;
use stdnum_centroamerica::{ValidationError, ni};

#[laravel::input]
#[validate(anyone)]
struct Registro {
    #[validate(required, StdNum::new("ni.cedula"), label = "cédula")]
    cedula: String,
    #[validate(StdNum::document(ni::Cedula { strict_letter: true, ..Default::default() }))]
    cedula_estricta: Option<String>,
    #[validate(StdNum::new("ni.ruc").message_for(ValidationError::Component, "RUC no válido."))]
    ruc: Option<String>,
    #[validate(StdNum::new("gt.nit").message("Revise el :document."))]
    nit: Option<String>,
}

fn valid() -> Registro {
    Registro {
        cedula: "001-010190-0001A".into(),
        cedula_estricta: Some("001-010190-0001N".into()),
        ruc: Some("J0310000000001".into()),
        nit: Some("576937-K".into()),
    }
}

fn messages(result: Result<(), Failure>) -> Value {
    match result {
        Ok(()) => json!({}),
        Err(Failure::Invalid(errors)) => json!(errors.errors()),
        Err(Failure::Failed(error)) => panic!("{error}"),
    }
}

#[tokio::test]
async fn accepts_valid_documents() {
    assert_eq!(messages(valid().validate().await), json!({}));
}

#[tokio::test]
async fn skips_missing_optional_documents() {
    let input = Registro {
        cedula_estricta: None,
        ruc: None,
        nit: None,
        ..valid()
    };
    assert_eq!(messages(input.validate().await), json!({}));
}

#[tokio::test]
async fn explains_why_each_document_was_rejected() {
    let input = Registro {
        cedula: "123".into(),
        cedula_estricta: Some("001-010190-0001A".into()),
        ruc: Some("0000300766011M".into()),
        nit: Some("576937-1".into()),
    };
    assert_eq!(
        messages(input.validate().await),
        json!({
            "cedula": ["El campo cédula no tiene el formato de cédula de Nicaragua."],
            "cedula_estricta": ["El dígito de control de cedula estricta no coincide."],
            "ruc": ["RUC no válido."],
            "nit": ["Revise el NIT de Guatemala."],
        })
    );
}

async fn validate_value(key: &str, value: Value) -> Value {
    let rules = Rules::new().field("documento", [Rule::custom(StdNum::new(key))]);
    let input = json!({ "documento": value });
    messages(rules.validate(input.as_object().unwrap()).await)
}

#[tokio::test]
async fn works_with_rules_built_in_code() {
    assert_eq!(
        validate_value("HN.identidad", json!("0829-1990-12345")).await,
        json!({"documento": [
            "El campo documento tiene datos que no son válidos para número de identidad de Honduras."
        ]})
    );
}

#[tokio::test]
async fn rejects_values_that_are_not_text() {
    let expected = json!({"documento": [
        "El campo documento no tiene el formato de MRZ de pasaporte (TD3)."
    ]});
    for value in [json!(123_456_789), json!(["P<UTO"]), json!(true)] {
        assert_eq!(validate_value("mrz.td3", value).await, expected);
    }
}

#[test]
#[should_panic(expected = "Documento no soportado: xx.nada")]
fn an_unknown_key_panics() {
    let _ = StdNum::new("xx.nada");
}
