use crate::normalize::group;
use crate::util::{number, require_digits, weighted_sum};
use crate::{Document, ValidationError};

/// DUI (RNPN): 8 dígitos + verificador (pesos 9..2, módulo 10; fórmula de código abierto),
/// `00000000-0`. Nivel: completa.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dui;

impl Document for Dui {
    fn validate(&self, input: &str) -> Result<(), ValidationError> {
        let compact = self.compact(input);
        require_digits(&compact, 9..=9)?;

        if check_digit(&compact) == number::<u32>(&compact[8..]) {
            Ok(())
        } else {
            Err(ValidationError::Checksum)
        }
    }

    fn format(&self, number: &str) -> String {
        group(self.compact(number), &[8, 1], '-')
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for Dui {
    fn generate(&self) -> String {
        let body = crate::random::digits(8);
        let check = check_digit(&body);
        format!("{body}{check}")
    }
}

/// Verificador de los 8 primeros dígitos.
fn check_digit(digits: &str) -> u32 {
    (10 - weighted_sum(digits, (2..=9).rev()) % 10) % 10
}
