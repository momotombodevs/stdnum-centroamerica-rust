use std::fmt;

use crate::data::guatemala::MUNICIPIOS_POR_DEPARTAMENTO;
use crate::data::municipality_count;
use crate::normalize::group;
use crate::util::{number, require_digits, weighted_sum};
use crate::{Document, Parse, ValidationError};

/// DPI / CUI (RENAP): 8 dígitos + verificador + departamento (2) + municipio (2),
/// `0000 00000 0000`. Nivel: completa (fórmula de código abierto, geografía del INE).
///
/// Los nacidos en el extranjero llevan 0101 y los naturalizados y extranjeros domiciliados
/// el municipio donde se inscribieron (Acuerdo de Directorio 59-2014, art. 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dpi {
    /// Exige un municipio que exista en el departamento. Con `false` acepta cualquiera desde
    /// 01, por si la numeración del RENAP difiriera de la del INE. Por defecto, `true`.
    pub strict_municipality: bool,
}

impl Default for Dpi {
    fn default() -> Self {
        Self {
            strict_municipality: true,
        }
    }
}

/// Componentes de un DPI.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DpiData {
    /// Los ocho dígitos del número de registro.
    pub serial: String,
    /// Departamento, 1-22.
    pub department_code: u8,
    /// Municipio dentro del departamento.
    pub municipality_code: u8,
}

/// Omite los datos que identifican a la persona, para que no acaben en registros ni en mensajes de `panic!`.
impl fmt::Debug for DpiData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DpiData")
            .field("department_code", &self.department_code)
            .field("municipality_code", &self.municipality_code)
            .finish_non_exhaustive()
    }
}

impl Dpi {
    fn check(self, compact: &str) -> Result<(), ValidationError> {
        require_digits(compact, 13..=13)?;

        let municipality: u8 = number(&compact[11..13]);
        let highest =
            match municipality_count(&MUNICIPIOS_POR_DEPARTAMENTO, number(&compact[9..11])) {
                0 => 0,
                _ if !self.strict_municipality => 99,
                count => count,
            };
        if !(1..=highest).contains(&municipality) {
            return Err(ValidationError::Component);
        }

        if check_digit(compact) == number::<u32>(&compact[8..9]) {
            Ok(())
        } else {
            Err(ValidationError::Checksum)
        }
    }
}

impl Document for Dpi {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        self.check(&self.compact(number))
    }

    fn format(&self, number: &str) -> String {
        group(self.compact(number), &[4, 5, 4], ' ')
    }
}

impl Parse for Dpi {
    type Output = DpiData;

    fn parse(&self, input: &str) -> Option<DpiData> {
        let compact = self.compact(input);
        self.check(&compact).ok()?;

        Some(DpiData {
            serial: compact[..8].to_owned(),
            department_code: number(&compact[9..11]),
            municipality_code: number(&compact[11..13]),
        })
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for Dpi {
    fn generate(&self) -> String {
        use crate::random::{between, digits};

        let (serial, check) = loop {
            let serial = digits(8);
            let check = check_digit(&serial);
            if check < 10 {
                break (serial, check);
            }
        };
        let index = between(0..MUNICIPIOS_POR_DEPARTAMENTO.len());
        let municipality = between(1..=MUNICIPIOS_POR_DEPARTAMENTO[index]);

        format!("{serial}{check}{:02}{municipality:02}", index + 1)
    }
}

/// Verificador de los 8 primeros dígitos; 10 no es un dígito y nunca aparece en un CUI.
fn check_digit(digits: &str) -> u32 {
    weighted_sum(digits, 2..=9) % 11
}
