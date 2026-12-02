use crate::normalize::group_last;
use crate::util::{is_digits, weighted_sum};
use crate::{Document, ValidationError};

/// NIT (SAT): módulo 11, verificador `0`-`9` o `K`. Nivel: completa (fórmula de código abierto).
///
/// Desde 2023-10-04 los NIT nuevos son los primeros 9 dígitos del CUI; con cuerpo de 8
/// dígitos ambos verificadores coinciden (los pesos 9..2 y 2..9 suman 11), por lo que no
/// requiere regla aparte. `CF` (consumidor final) no es un NIT y se rechaza.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Nit;

impl Document for Nit {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        let mut body = self.compact(number);
        let check = body.pop().ok_or(ValidationError::Format)?;
        if !is_digits(&body, 1..=11) || !matches!(check, '0'..='9' | 'K') {
            return Err(ValidationError::Format);
        }

        if check_digit(&body) == check {
            Ok(())
        } else {
            Err(ValidationError::Checksum)
        }
    }

    fn format(&self, number: &str) -> String {
        group_last(self.compact(number))
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for Nit {
    fn generate(&self) -> String {
        let mut number = crate::random::digits_without_leading_zero(crate::random::between(5..=8));
        number.push(check_digit(&number));
        number
    }
}

fn check_digit(body: &str) -> char {
    let sum = weighted_sum(body, (2..=12).rev().skip(11 - body.len()));
    char::from_digit((11 - sum % 11) % 11, 10).unwrap_or('K')
}
