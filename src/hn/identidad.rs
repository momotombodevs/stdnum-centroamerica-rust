use std::fmt;

use crate::data::honduras::{MUNICIPIOS_POR_DEPARTAMENTO, SPECIAL_CODES};
use crate::data::municipality_count;
use crate::normalize::group;
use crate::util::{number, require_digits, today};
use crate::{Document, Parse, ValidationError};

/// Número de identidad (RNP): departamento (2) + municipio (2) + año de inscripción (4) +
/// correlativo (5), `0000-0000-00000`. Nivel: formato + geografía; no hay dígito verificador.
///
/// El año no puede ser futuro (fecha UTC del sistema). Acepta los códigos especiales oficiales
/// 0880 (doble nacionalidad) y 0890 (naturalizados; el año es el del acuerdo).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Identidad;

/// Componentes de un número de identidad de Honduras.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct IdentidadData {
    /// Departamento, 1-18; `None` con un código especial.
    pub department_code: Option<u8>,
    /// Municipio dentro del departamento; `None` con un código especial.
    pub municipality_code: Option<u8>,
    /// Año de inscripción (en los naturalizados, el del acuerdo).
    pub registration_year: u16,
    /// Correlativo de cinco dígitos.
    pub sequence: String,
    /// `0880` (doble nacionalidad) o `0890` (naturalizados).
    pub special_code: Option<String>,
}

/// Omite los datos que identifican a la persona, para que no acaben en registros ni en mensajes de `panic!`.
impl fmt::Debug for IdentidadData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IdentidadData")
            .field("department_code", &self.department_code)
            .field("municipality_code", &self.municipality_code)
            .field("special_code", &self.special_code)
            .finish_non_exhaustive()
    }
}

fn check(compact: &str, current_year: u16) -> Result<(), ValidationError> {
    require_digits(compact, 13..=13)?;

    if !(1800..=current_year).contains(&number(&compact[4..8])) {
        return Err(ValidationError::Component);
    }
    if SPECIAL_CODES.contains(&&compact[..4]) {
        return Ok(());
    }

    let municipalities = municipality_count(&MUNICIPIOS_POR_DEPARTAMENTO, number(&compact[..2]));
    if (1..=municipalities).contains(&number(&compact[2..4])) {
        Ok(())
    } else {
        Err(ValidationError::Component)
    }
}

impl Document for Identidad {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        check(&self.compact(number), today().0)
    }

    fn format(&self, number: &str) -> String {
        group(self.compact(number), &[4, 4, 5], '-')
    }
}

impl Parse for Identidad {
    type Output = IdentidadData;

    fn parse(&self, input: &str) -> Option<IdentidadData> {
        let compact = self.compact(input);
        check(&compact, today().0).ok()?;

        let code = &compact[..4];
        let is_special = SPECIAL_CODES.contains(&code);
        Some(IdentidadData {
            department_code: (!is_special).then(|| number(&code[..2])),
            municipality_code: (!is_special).then(|| number(&code[2..])),
            registration_year: number(&compact[4..8]),
            sequence: compact[8..].to_owned(),
            special_code: is_special.then(|| code.to_owned()),
        })
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for Identidad {
    fn generate(&self) -> String {
        use crate::random::{between, digits};

        let index = between(0..MUNICIPIOS_POR_DEPARTAMENTO.len());
        let municipality = between(1..=MUNICIPIOS_POR_DEPARTAMENTO[index]);
        let year = between(1950..=2005);

        format!("{:02}{municipality:02}{year}{}", index + 1, digits(5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_years_before_1800_or_after_the_current_one() {
        assert_eq!(check("0801180000001", 2026), Ok(()));
        assert_eq!(check("0801202600001", 2026), Ok(()));
        assert_eq!(
            check("0801179900001", 2026),
            Err(ValidationError::Component)
        );
        assert_eq!(
            check("0801202700001", 2026),
            Err(ValidationError::Component)
        );
    }
}
