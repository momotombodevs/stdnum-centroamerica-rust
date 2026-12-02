use super::cedula::{groups, is_province, read};
use crate::normalize::with_single_dashes;
use crate::util::is_digits;
use crate::{Document, ValidationError};

/// RUC (DGI): alfanumérico de 5 a 21 posiciones, con letras y guiones. Nivel: formato.
///
/// No valida el DV: lo asigna el sistema de la DGI, que no publica la fórmula. Formas aceptadas:
/// - persona natural: la cédula;
/// - extranjeros con cédula PE, como los muestra la ficha técnica de factura electrónica:
///   `PE-4-000-000` y `8-PE-3824-523`;
/// - Número Tributario (extranjeros sin cédula): `8-NT-000-00`;
/// - persona jurídica, tres grupos del Registro Público: `00023824-0930-212623`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ruc;

impl Document for Ruc {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        let normalized = self.format(number);
        let groups = groups(&normalized);

        let has_valid_groups = read(&groups).is_some()
            || match *groups {
                ["PE", a, b, c] => [a, b, c].iter().all(|group| is_digits(group, 1..=6)),
                [province, "PE" | "NT", a, b] => {
                    is_province(province) && is_digits(a, 1..=6) && is_digits(b, 1..=6)
                }
                [a, b, c] => is_digits(a, 1..=10) && is_digits(b, 1..=6) && is_digits(c, 1..=8),
                _ => false,
            };

        if (5..=21).contains(&normalized.len()) && has_valid_groups {
            Ok(())
        } else {
            Err(ValidationError::Format)
        }
    }

    fn format(&self, number: &str) -> String {
        with_single_dashes(number)
    }
}

/// Una cédula es un RUC válido (persona natural).
#[cfg(feature = "generate")]
impl crate::Generate for Ruc {
    fn generate(&self) -> String {
        super::Cedula.generate()
    }
}
