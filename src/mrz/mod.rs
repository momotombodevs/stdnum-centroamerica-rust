//! Zona de lectura mecánica (MRZ) de ICAO Doc 9303, con sus dígitos de control.
//!
//! Se recibe con o sin saltos de línea: las líneas tienen longitud fija, así que
//! [`compact`](crate::Document::compact) las concatena y [`format`](crate::Document::format)
//! las separa.

mod fields;
#[cfg(feature = "generate")]
mod sample;
mod td1;
mod td2;
mod td3;

pub use td1::Td1;
pub use td2::Td2;
pub use td3::Td3;

use std::fmt;

use crate::ValidationError;
use crate::normalize::{compact, group};
use fields::MrzFields;

/// Datos de una MRZ válida. Las fechas son AAMMDD tal como aparecen: el siglo no se infiere.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MrzData {
    /// Tipo de documento, p. ej. `P` (pasaporte) o `I` (cédula).
    pub document_code: String,
    /// Código ICAO del emisor, p. ej. `GTM`.
    pub issuing_state: String,
    /// Apellidos.
    pub surname: String,
    /// Nombres.
    pub given_names: String,
    /// Número de documento completo.
    pub document_number: String,
    /// Código ICAO de la nacionalidad.
    pub nationality: String,
    /// AAMMDD, con `<<` en el año, el mes o el día que se desconozca, o `None` si no se especifica.
    pub birth_date: Option<String>,
    /// `M`, `F` o `X`; `None` si no se especifica.
    pub sex: Option<char>,
    /// AAMMDD, o `None` si no se especifica.
    pub expiry_date: Option<String>,
    /// Número personal u otros datos opcionales, sin relleno. En TD1 se juntan los dos campos.
    pub optional_data: String,
}

/// Omite los datos que identifican a la persona, para que no acaben en registros ni en mensajes de `panic!`.
impl fmt::Debug for MrzData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MrzData")
            .field("document_code", &self.document_code)
            .field("issuing_state", &self.issuing_state)
            .finish_non_exhaustive()
    }
}

/// Dígito de control ICAO (pesos 7-3-1) de un campo de caracteres `A-Z`, `0-9` y `<`;
/// cualquier otro cuenta como `<`.
///
/// ```
/// assert_eq!(stdnum_centroamerica::mrz::check_digit("L898902C3"), 6);
/// ```
#[must_use]
pub fn check_digit(field: &str) -> u8 {
    check_digit_of(&[field])
}

/// Dígito de control de varios trozos como si fueran un solo campo.
fn check_digit_of(parts: &[&str]) -> u8 {
    let sum = parts
        .iter()
        .flat_map(|part| part.bytes())
        .zip([7, 3, 1].into_iter().cycle())
        .fold(0, |sum, (byte, weight)| {
            let value = match byte {
                b'0'..=b'9' => byte - b'0',
                b'A'..=b'Z' => byte - b'A' + 10,
                _ => 0,
            };
            (sum + u16::from(value) * weight) % 10
        });
    u8::try_from(sum).unwrap_or_default()
}

/// Lo que distingue a un formato de MRZ de otro.
struct Layout {
    line_length: usize,
    lines: usize,
    /// Primeras letras admitidas en el código de documento.
    document_codes: &'static [u8],
    /// Separa los campos de una MRZ compacta de la longitud de este formato, toda ASCII.
    fields: fn(&str) -> MrzFields<'_>,
}

impl Layout {
    fn read<'a>(&self, compact: &'a str) -> Result<MrzFields<'a>, ValidationError> {
        let has_valid_characters = compact
            .bytes()
            .all(|b| matches!(b, b'A'..=b'Z' | b'0'..=b'9' | b'<'));
        if compact.len() != self.line_length * self.lines || !has_valid_characters {
            return Err(ValidationError::Format);
        }

        let fields = (self.fields)(compact);
        fields.check(self.document_codes)?;
        Ok(fields)
    }

    fn validate(&self, mrz: &str) -> Result<(), ValidationError> {
        self.read(&compact(mrz)).map(|_| ())
    }

    fn parse(&self, mrz: &str) -> Option<MrzData> {
        self.read(&compact(mrz)).ok().map(|fields| fields.to_data())
    }

    fn format(&self, mrz: &str) -> String {
        let compact = compact(mrz);
        if compact.len() % self.line_length != 0 {
            return compact;
        }
        let sizes = vec![self.line_length; compact.len() / self.line_length];
        group(compact, &sizes, '\n')
    }
}

macro_rules! impl_mrz_document {
    ($name:ident) => {
        impl crate::Document for $name {
            fn validate(&self, mrz: &str) -> Result<(), crate::ValidationError> {
                LAYOUT.validate(mrz)
            }

            fn format(&self, mrz: &str) -> String {
                LAYOUT.format(mrz)
            }
        }

        impl crate::Parse for $name {
            type Output = super::MrzData;

            fn parse(&self, mrz: &str) -> Option<super::MrzData> {
                LAYOUT.parse(mrz)
            }
        }
    };
}
use impl_mrz_document;
