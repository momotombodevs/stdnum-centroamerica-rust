use super::Cedula;
use crate::util::is_digits;
use crate::{Document, ValidationError};

const PREFIXES: [char; 4] = ['J', 'N', 'R', 'E'];

/// RUC (DGI), 14 caracteres. Nivel: formato.
///
/// Personas jurídicas `J` + 13 dígitos; nacionales sin cédula `N`, residentes extranjeros `R`,
/// no residentes `E`; nacionales con cédula usan el número de cédula. Los que inician con
/// cuatro ceros no son válidos. Fuente: DGI, AVISO/072/05-2022 (Disposición Administrativa
/// General 01-2013).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ruc {
    /// Cédula con la que se validan los RUC de personas con cédula.
    pub cedula: Cedula,
}

impl Document for Ruc {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        let compact = self.compact(number);
        if compact.starts_with("0000") {
            return Err(ValidationError::Component);
        }

        match compact.strip_prefix(PREFIXES) {
            Some(digits) if is_digits(digits, 13..=13) => Ok(()),
            _ => self.cedula.validate(&compact),
        }
    }

    fn format(&self, number: &str) -> String {
        let compact = self.compact(number);
        if compact.starts_with(PREFIXES) {
            compact
        } else {
            self.cedula.format(&compact)
        }
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for Ruc {
    fn generate(&self) -> String {
        format!(
            "{}{}",
            crate::random::pick(&PREFIXES),
            crate::random::digits(13)
        )
    }
}
