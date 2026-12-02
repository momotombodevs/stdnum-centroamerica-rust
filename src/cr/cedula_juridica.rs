use crate::normalize::group;
use crate::util::require_digits;
use crate::{Document, ValidationError};

/// Cédula jurídica: 10 dígitos (Hacienda, anexos v4.4), `0-000-000000`. Nivel: formato.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CedulaJuridica;

impl Document for CedulaJuridica {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        require_digits(&self.compact(number), 10..=10)
    }

    fn format(&self, number: &str) -> String {
        group(self.compact(number), &[1, 3, 6], '-')
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for CedulaJuridica {
    fn generate(&self) -> String {
        crate::random::digits(10)
    }
}
