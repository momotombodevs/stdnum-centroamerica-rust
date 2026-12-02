use crate::util::require_digits;
use crate::{Document, ValidationError};

/// RTN (SAR): 14 dígitos; en personas naturales es el número de identidad + 1 dígito. Nivel: formato.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rtn;

impl Document for Rtn {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        require_digits(&self.compact(number), 14..=14)
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for Rtn {
    fn generate(&self) -> String {
        crate::random::digits(14)
    }
}
