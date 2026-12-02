use crate::normalize::group;
use crate::util::require_digits_without_leading_zero;
use crate::{Document, ValidationError};

/// Cédula de identidad (TSE): 9 dígitos sin cero inicial, `0-0000-0000`. Nivel: formato.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CedulaFisica;

impl Document for CedulaFisica {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        require_digits_without_leading_zero(&self.compact(number), 9..=9)
    }

    fn format(&self, number: &str) -> String {
        group(self.compact(number), &[1, 4, 4], '-')
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for CedulaFisica {
    fn generate(&self) -> String {
        crate::random::digits_without_leading_zero(9)
    }
}
