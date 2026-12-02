use crate::normalize::group_last;
use crate::util::require_digits;
use crate::{Document, ValidationError};

/// NRC (Ministerio de Hacienda): 1 a 8 dígitos, según los esquemas DTE. Nivel: formato.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Nrc;

impl Document for Nrc {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        require_digits(&self.compact(number), 1..=8)
    }

    fn format(&self, number: &str) -> String {
        group_last(self.compact(number))
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for Nrc {
    fn generate(&self) -> String {
        crate::random::digits(crate::random::between(1..=8))
    }
}
