use std::fmt;

use crate::normalize::with_single_dashes;
use crate::util::{is_digits, number};
use crate::{Document, Parse, ValidationError};

/// Cédula de identidad personal (Tribunal Electoral). Nivel: formato; no tiene dígito verificador.
///
/// Formas oficiales (Decreto 53 de 1958, art. 9, según la página del Tribunal Electoral):
/// - nacimiento: `P-TOMO-ASIENTO`, `8-926-1601`
/// - nacido en el extranjero: `PE-TOMO-ASIENTO`, `PE-5-687`
/// - naturalizado: `N-TOMO-ASIENTO`, `N-19-473`
/// - extranjero domiciliado: `E-P-ORDEN`, `E-8-12345`
///
/// No oficial (fuentes de terceros): las provincias 10-13 y los sufijos `PI` (indígena) y `AV`
/// (anterior al Registro Civil) entre la provincia y el tomo. Las longitudes son permisivas.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cedula;

/// Tipo de cédula de Panamá, según el prefijo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CedulaKind {
    /// Nacido en Panamá: `P-TOMO-ASIENTO`.
    Birth,
    /// Nacido en el extranjero: `PE-TOMO-ASIENTO`.
    BornAbroad,
    /// Naturalizado: `N-TOMO-ASIENTO`.
    Naturalized,
    /// Extranjero domiciliado: `E-P-ORDEN`.
    ForeignResident,
}

/// Componentes de una cédula de Panamá, tal como aparecen en el número.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CedulaData {
    /// Tipo de cédula.
    pub kind: CedulaKind,
    /// Provincia (1-9 oficial; 10-13 de fuentes de terceros); `None` en `PE` y `N`.
    pub province_code: Option<u8>,
    /// `PI` (indígena) o `AV` (anterior al Registro Civil); fuentes de terceros.
    pub suffix: Option<String>,
    /// Tomo; `None` en la cédula de extranjero domiciliado.
    pub volume: Option<String>,
    /// Asiento (en la de extranjero domiciliado, el número de orden).
    pub entry: String,
}

/// Omite los datos que identifican a la persona, para que no acaben en registros ni en mensajes de `panic!`.
impl fmt::Debug for CedulaData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CedulaData")
            .field("kind", &self.kind)
            .field("province_code", &self.province_code)
            .finish_non_exhaustive()
    }
}

pub(super) struct Reading<'a> {
    kind: CedulaKind,
    province: Option<&'a str>,
    suffix: Option<&'a str>,
    volume: Option<&'a str>,
    entry: &'a str,
}

pub(super) fn is_province(text: &str) -> bool {
    matches!(text.as_bytes(), [b'1'..=b'9'] | [b'1', b'0'..=b'3'])
}

/// Lee los grupos de una cédula ya separados por guion; `None` si no tienen una forma válida.
pub(super) fn read<'a>(groups: &[&'a str]) -> Option<Reading<'a>> {
    let (kind, province, suffix, volume, entry) = match *groups {
        ["PE", volume, entry] => (CedulaKind::BornAbroad, None, None, Some(volume), entry),
        ["N", volume, entry] => (CedulaKind::Naturalized, None, None, Some(volume), entry),
        ["E", province, entry] => (
            CedulaKind::ForeignResident,
            Some(province),
            None,
            None,
            entry,
        ),
        [province, volume, entry] => (CedulaKind::Birth, Some(province), None, Some(volume), entry),
        [province, suffix @ ("PI" | "AV"), volume, entry] => (
            CedulaKind::Birth,
            Some(province),
            Some(suffix),
            Some(volume),
            entry,
        ),
        _ => return None,
    };
    let entry_length = if kind == CedulaKind::ForeignResident {
        7
    } else {
        6
    };

    let is_valid = province.is_none_or(is_province)
        && volume.is_none_or(|volume| is_digits(volume, 1..=6))
        && is_digits(entry, 1..=entry_length);
    is_valid.then_some(Reading {
        kind,
        province,
        suffix,
        volume,
        entry,
    })
}

/// Grupos de un número normalizado. Ninguna forma pasa de cuatro, así que el quinto
/// conserva todo el resto y basta para rechazarlo.
pub(super) fn groups(normalized: &str) -> Vec<&str> {
    normalized.splitn(5, '-').collect()
}

impl Document for Cedula {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        match read(&groups(&self.format(number))) {
            Some(_) => Ok(()),
            None => Err(ValidationError::Format),
        }
    }

    fn format(&self, number: &str) -> String {
        with_single_dashes(number)
    }
}

impl Parse for Cedula {
    type Output = CedulaData;

    fn parse(&self, input: &str) -> Option<CedulaData> {
        let normalized = self.format(input);
        let reading = read(&groups(&normalized))?;

        Some(CedulaData {
            kind: reading.kind,
            province_code: reading.province.map(number),
            suffix: reading.suffix.map(str::to_owned),
            volume: reading.volume.map(str::to_owned),
            entry: reading.entry.to_owned(),
        })
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for Cedula {
    fn generate(&self) -> String {
        use crate::random::between;

        format!(
            "{}-{}-{}",
            between(1..=9),
            between(1..=999),
            between(1..=99_999)
        )
    }
}
