use crate::util::require_digits_without_leading_zero;
use crate::{Document, ValidationError};

/// DIMEX (Migración): 11 o 12 dígitos sin cero inicial. Nivel: formato.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dimex;

impl Document for Dimex {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        require_digits_without_leading_zero(&self.compact(number), 11..=12)
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for Dimex {
    fn generate(&self) -> String {
        crate::random::digits_without_leading_zero(crate::random::between(11..=12))
    }
}
