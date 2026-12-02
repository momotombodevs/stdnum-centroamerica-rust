//! Regla de validación para Laravel Rust.
//!
//! ```
//! use stdnum_centroamerica::laravel::StdNum;
//! use stdnum_centroamerica::{ValidationError, ni};
//!
//! #[laravel::input]
//! #[validate(anyone)]
//! pub struct Registro {
//!     #[validate(required, StdNum::new("ni.cedula"), label = "cédula")]
//!     cedula: String,
//!
//!     #[validate(StdNum::document(ni::Cedula { strict_letter: true, ..Default::default() }))]
//!     cedula_estricta: Option<String>,
//!
//!     #[validate(
//!         required,
//!         StdNum::new("ni.ruc").message_for(ValidationError::Component, "RUC no válido.")
//!     )]
//!     ruc: String,
//! }
//! ```

use ::laravel::validation::{Field, InputValue, Message, RuleError, ValidationRule};

use crate::{AnyDocument, Document, DocumentInfo, ValidationError, by_key};

/// Regla que valida un documento, con un mensaje según el motivo del fallo.
///
/// Como el resto de reglas, no se ejecuta sobre valores vacíos: combínela con `required`. Un
/// valor que no es texto se rechaza con el mensaje de [`ValidationError::Format`].
///
/// Los mensajes admiten `:attribute` y `:document` (p. ej. `cédula de Nicaragua`), y nunca
/// incluyen el número. Para usar el mismo mensaje con cualquier fallo, encadene el
/// `.message(...)` que Laravel Rust añade a toda regla.
#[derive(Debug, Clone, Copy)]
pub struct StdNum {
    document: AnyDocument,
    format: &'static str,
    component: &'static str,
    checksum: &'static str,
}

impl StdNum {
    /// Regla del documento de una clave, p. ej. `ni.cedula`, con sus opciones por defecto.
    ///
    /// # Panics
    ///
    /// Si la clave no existe: es un error del programador, no del usuario.
    #[must_use]
    pub fn new(key: &str) -> Self {
        match by_key(key) {
            Ok(document) => Self::document(document),
            Err(error) => panic!("{error}"),
        }
    }

    /// Regla de un documento con sus opciones.
    #[must_use]
    pub fn document(document: impl Into<AnyDocument>) -> Self {
        Self {
            document: document.into(),
            format: "El campo :attribute no tiene el formato de :document.",
            component: "El campo :attribute tiene datos que no son válidos para :document.",
            checksum: "El dígito de control de :attribute no coincide.",
        }
    }

    /// Reemplaza el mensaje de un motivo de fallo.
    #[must_use]
    pub fn message_for(mut self, error: ValidationError, message: &'static str) -> Self {
        match error {
            ValidationError::Format => self.format = message,
            ValidationError::Component => self.component = message,
            ValidationError::Checksum => self.checksum = message,
        }
        self
    }

    fn template(&self, error: ValidationError) -> &'static str {
        match error {
            ValidationError::Format => self.format,
            ValidationError::Component => self.component,
            ValidationError::Checksum => self.checksum,
        }
    }
}

impl ValidationRule for StdNum {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value else {
            return Ok(());
        };

        InputValue::as_str(value)
            .ok_or(ValidationError::Format)
            .and_then(|number| self.document.validate(number))
            .map_err(|error| {
                let message = Message::new(self.template(error))
                    .with("document", label(self.document.info()));
                field.reject(message)
            })
    }
}

/// Nombre para mensajes: `cédula de Nicaragua`, `NIT de Guatemala`, `MRZ de pasaporte (TD3)`.
fn label(info: &DocumentInfo) -> String {
    let is_acronym = info.name.chars().take(2).all(char::is_uppercase);
    let name = if is_acronym {
        info.name.to_owned()
    } else {
        info.name.to_lowercase()
    };

    let country = match info.country {
        "GT" => "Guatemala",
        "SV" => "El Salvador",
        "HN" => "Honduras",
        "NI" => "Nicaragua",
        "CR" => "Costa Rica",
        "PA" => "Panamá",
        _ => return name,
    };
    format!("{name} de {country}")
}
