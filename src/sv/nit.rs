use super::Dui;
use crate::normalize::group;
use crate::util::{number, require_digits, weighted_sum};
use crate::{Document, ValidationError};

/// NIT (Ministerio de Hacienda), `0000-000000-000-0`. Nivel: completa.
///
/// Los esquemas DTE aceptan 14 dígitos o 9 (el DUI, que sirve como NIT de las personas
/// naturales); el de 9 se valida como DUI.
///
/// Verificador de 14 dígitos: fórmula de la librería abierta idsv-php (Hacienda no la
/// publica). Los tres NIT de muestra de la guía DTE de la DGII la cumplen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Nit {
    /// DUI con el que se validan los NIT de 9 dígitos.
    pub dui: Dui,
}

impl Document for Nit {
    fn validate(&self, input: &str) -> Result<(), ValidationError> {
        let compact = self.compact(input);
        if compact.len() == 9 {
            return self.dui.validate(&compact);
        }
        require_digits(&compact, 14..=14)?;

        if check_digit(&compact) == number::<u32>(&compact[13..]) {
            Ok(())
        } else {
            Err(ValidationError::Checksum)
        }
    }

    fn format(&self, number: &str) -> String {
        let compact = self.compact(number);
        if compact.len() == 9 {
            self.dui.format(&compact)
        } else {
            group(compact, &[4, 6, 3, 1], '-')
        }
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for Nit {
    fn generate(&self) -> String {
        let body = crate::random::digits(13);
        let check = check_digit(&body);
        format!("{body}{check}")
    }
}

/// Verificador de los 13 primeros dígitos; la fórmula depende del correlativo (posiciones 11-13).
fn check_digit(nit: &str) -> u32 {
    if number::<u16>(&nit[10..13]) <= 100 {
        let remainder = weighted_sum(nit, (2..=14).rev()) % 11;
        return if remainder == 10 { 0 } else { remainder };
    }

    let weights = [2, 7, 6, 5, 4, 3].into_iter().cycle().take(13);
    let remainder = weighted_sum(nit, weights) % 11;
    if remainder > 1 { 11 - remainder } else { 0 }
}
