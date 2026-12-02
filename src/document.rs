use crate::ValidationError;
use crate::normalize;

/// Documento que se puede validar y formatear.
///
/// Para un documento propio basta con implementar [`validate`](Document::validate):
///
/// ```
/// use stdnum_centroamerica::{Document, ValidationError};
///
/// struct Carnet;
///
/// impl Document for Carnet {
///     fn validate(&self, number: &str) -> Result<(), ValidationError> {
///         match self.compact(number).strip_prefix('C') {
///             Some("001") => Ok(()),
///             _ => Err(ValidationError::Format),
///         }
///     }
/// }
///
/// assert!(Carnet.is_valid("c-001"));
/// ```
pub trait Document {
    /// Primer error del número, o `Ok(())` si es válido.
    ///
    /// # Errors
    ///
    /// Devuelve el [`ValidationError`] de la primera regla que no se cumple.
    fn validate(&self, number: &str) -> Result<(), ValidationError>;

    /// Indica si el número es válido.
    fn is_valid(&self, number: &str) -> bool {
        self.validate(number).is_ok()
    }

    /// Quita espacios, guiones y caracteres invisibles, y pasa a mayúsculas ASCII. No valida.
    fn compact(&self, number: &str) -> String {
        normalize::compact(number)
    }

    /// Forma legible del número. No valida: si no se puede agrupar, devuelve el compacto.
    fn format(&self, number: &str) -> String {
        self.compact(number)
    }
}

/// Documento cuyo número codifica datos (fecha de nacimiento, municipio, tipo).
pub trait Parse: Document {
    /// Componentes del número.
    type Output;

    /// Componentes de un número válido, o `None` si no lo es. Son datos personales: no se
    /// contrastan con ningún registro, solo se leen de la estructura del número.
    fn parse(&self, number: &str) -> Option<Self::Output>;
}

/// Documento capaz de producir números sintéticos que pasan su propia validación.
#[cfg(feature = "generate")]
pub trait Generate: Document {
    /// Número aleatorio válido, sin separadores salvo que el documento los exija (Panamá).
    /// Puede coincidir por azar con uno real.
    fn generate(&self) -> String;
}
