use std::fmt;

use crate::data::nicaragua::{CODES, FOREIGN_CODE, MAX_CODE};
use crate::normalize::group;
use crate::util::{check_date, is_digits, number, today};
use crate::{Document, Parse, ValidationError};

const LETTERS: [char; 23] = [
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K', 'L', 'M', 'N', 'P', 'Q', 'R', 'S', 'T', 'U',
    'V', 'W', 'X', 'Y',
];

/// Cédula de identidad (CSE): municipio (3) + fecha de nacimiento DDMMAA (6) + consecutivo (4)
/// + letra, `000-000000-0000A`. Nivel: formato.
///
/// Valida la fecha y el municipio en 001-640 (o 888, nacidos en el extranjero). El CSE no
/// publica la fórmula de la letra, así que por defecto solo se exige que sea una letra.
///
/// ```
/// use stdnum_centroamerica::{Document, ValidationError, ni};
///
/// let strict = ni::Cedula { strict_letter: true, ..Default::default() };
///
/// assert!(ni::Cedula::default().is_valid("001-010190-0001A"));
/// assert_eq!(strict.validate("001-010190-0001A"), Err(ValidationError::Checksum));
/// assert!(strict.is_valid("001-010190-0001N"));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Cedula {
    /// Exige un código de la lista conocida de municipios. Es de terceros y está incompleta,
    /// por lo que puede rechazar cédulas válidas.
    pub strict_municipality: bool,
    /// Comprueba la letra de control (módulo 23, fórmula no oficial).
    pub strict_letter: bool,
}

/// Componentes de una cédula de Nicaragua. El municipio y la letra no se contrastan con el CSE.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CedulaData {
    /// Código de municipio; 888 son nacidos en el extranjero (fuente única).
    pub municipality_code: u16,
    /// Día de nacimiento.
    pub birth_day: u8,
    /// Mes de nacimiento.
    pub birth_month: u8,
    /// Año de nacimiento con dos dígitos; el siglo no está en el número.
    pub birth_year_two_digits: u8,
    /// Consecutivo de cuatro dígitos.
    pub sequence: String,
    /// Letra de control tal como aparece.
    pub letter: char,
}

/// Omite los datos que identifican a la persona, para que no acaben en registros ni en mensajes de `panic!`.
impl fmt::Debug for CedulaData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CedulaData")
            .field("municipality_code", &self.municipality_code)
            .finish_non_exhaustive()
    }
}

impl CedulaData {
    /// Código 888: el número no indica un municipio.
    #[must_use]
    pub fn is_born_abroad(&self) -> bool {
        self.municipality_code == FOREIGN_CODE
    }

    /// Años de nacimiento posibles: 19AA o 20AA, sin los que dejarían la fecha en el futuro ni
    /// los que no tienen ese día. Puede quedar vacía: 29/02/01 no existe ni en 1901 ni en 2001.
    ///
    /// `today` es la fecha de referencia (año, mes, día); `None` usa la fecha UTC del sistema.
    ///
    /// ```
    /// use stdnum_centroamerica::{Parse, ni};
    ///
    /// let data = ni::Cedula::default().parse("001-150620-0001A").unwrap();
    ///
    /// assert_eq!(data.birth_year_candidates(Some((2026, 10, 20))), [1920, 2020]);
    /// assert_eq!(data.birth_year_candidates(Some((2020, 6, 14))), [1920]);
    /// ```
    #[must_use]
    pub fn birth_year_candidates(&self, today: Option<(u16, u8, u8)>) -> Vec<u16> {
        let today = today.unwrap_or_else(self::today);
        let (month, day) = (self.birth_month, self.birth_day);

        [1900, 2000]
            .into_iter()
            .map(|century| century + u16::from(self.birth_year_two_digits))
            .filter(|&year| check_date(year, month, day) && (year, month, day) <= today)
            .collect()
    }
}

impl Cedula {
    /// Letra de control de los 13 dígitos (módulo 23, fórmula no oficial). Un texto que no sea
    /// un número cuenta como 0.
    ///
    /// ```
    /// assert_eq!(stdnum_centroamerica::ni::Cedula::check_letter("0012510750012"), 'S');
    /// ```
    #[must_use]
    pub fn check_letter(digits: &str) -> char {
        let remainder = number::<u64>(digits) % 23;
        LETTERS[usize::try_from(remainder).unwrap_or_default()]
    }

    fn check(self, compact: &str) -> Result<(), ValidationError> {
        let (digits, letter) = compact
            .split_at_checked(13)
            .filter(|(digits, _)| is_digits(digits, 13..=13))
            .ok_or(ValidationError::Format)?;
        if !matches!(letter.as_bytes(), [b'A'..=b'Z']) {
            return Err(ValidationError::Format);
        }

        if !self.is_known_municipality(number(&digits[..3]))
            || !check_date(2000, number(&digits[5..7]), number(&digits[3..5]))
        {
            return Err(ValidationError::Component);
        }

        if self.strict_letter && !letter.starts_with(Self::check_letter(digits)) {
            return Err(ValidationError::Checksum);
        }
        Ok(())
    }

    fn is_known_municipality(self, code: u16) -> bool {
        code == FOREIGN_CODE
            || ((1..=MAX_CODE).contains(&code)
                && (!self.strict_municipality || CODES.binary_search(&code).is_ok()))
    }
}

impl Document for Cedula {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        self.check(&self.compact(number))
    }

    fn format(&self, number: &str) -> String {
        group(self.compact(number), &[3, 6, 5], '-')
    }
}

impl Parse for Cedula {
    type Output = CedulaData;

    fn parse(&self, input: &str) -> Option<CedulaData> {
        let compact = self.compact(input);
        self.check(&compact).ok()?;

        Some(CedulaData {
            municipality_code: number(&compact[..3]),
            birth_day: number(&compact[3..5]),
            birth_month: number(&compact[5..7]),
            birth_year_two_digits: number(&compact[7..9]),
            sequence: compact[9..13].to_owned(),
            letter: compact.chars().next_back()?,
        })
    }
}

#[cfg(feature = "generate")]
impl crate::Generate for Cedula {
    fn generate(&self) -> String {
        use crate::random::{between, digits, pick};

        let mut number = format!(
            "{:03}{:02}{:02}{:02}{}",
            pick(&CODES),
            between(1..=28),
            between(1..=12),
            between(0..=99),
            digits(4),
        );
        number.push(Self::check_letter(&number));
        number
    }
}
