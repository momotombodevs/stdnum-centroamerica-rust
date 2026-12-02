use crate::util::require_digits;
use crate::{Document, ValidationError};

/// NITE (Tributación): 10 dígitos. Nivel: formato.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Nite;

impl Document for Nite {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        require_digits(&self.compact(number), 10..=10)
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for Nite {
    fn generate(&self) -> String {
        crate::random::digits(10)
    }
}
