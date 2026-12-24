use std::error::Error;
use std::fmt;

/// Motivo por el que un número no es válido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ValidationError {
    /// Longitud, caracteres o estructura incorrectos.
    Format,
    /// Un componente (fecha, departamento, municipio, prefijo) fuera de lo permitido.
    Component,
    /// El dígito o la letra de control no coincide.
    Checksum,
}

impl ValidationError {
    /// Identificador estable: `format`, `component` o `checksum`, igual que en PHP.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Format => "format",
            Self::Component => "component",
            Self::Checksum => "checksum",
        }
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Format => "la longitud, los caracteres o la estructura no son correctos",
            Self::Component => "un componente del número está fuera de lo permitido",
            Self::Checksum => "el dígito o la letra de control no coincide",
        })
    }
}

impl Error for ValidationError {}

/// Uso incorrecto de la API por clave; nunca depende del número que se valida.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DocumentError {
    /// No existe un documento con esa clave.
    UnknownDocument(String),
    /// El documento no acepta alguna de las opciones.
    UnsupportedOptions {
        /// Clave del documento.
        key: &'static str,
        /// Opciones que no acepta, con el nombre que usa PHP.
        unsupported: Vec<&'static str>,
        /// Opciones que sí acepta.
        accepted: &'static [&'static str],
    },
    /// El número de este documento no codifica datos que leer.
    NotParseable(&'static str),
}

impl fmt::Display for DocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownDocument(key) => write!(f, "Documento no soportado: {key}"),
            Self::UnsupportedOptions {
                key,
                unsupported,
                accepted,
            } => {
                let unsupported = unsupported.join(", ");
                let accepted = match accepted {
                    [] => "ninguna".to_owned(),
                    accepted => accepted.join(", "),
                };
                write!(
                    f,
                    "Opciones no soportadas por {key}: {unsupported}. Acepta: {accepted}"
                )
            }
            Self::NotParseable(key) => {
                write!(f, "El documento {key} no tiene componentes que leer")
            }
        }
    }
}

impl Error for DocumentError {}
