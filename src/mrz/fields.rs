use super::{MrzData, check_digit_of};
use crate::ValidationError;
use crate::util::{check_date, is_digits, number};

const UNKNOWN_DATE: &str = "<<<<<<";
/// Año, mes o día desconocido.
const UNKNOWN_PART: &str = "<<";

/// Campos de una MRZ compacta, ya separados de la disposición de líneas de cada formato.
/// Los que la especificación reparte en varios tramos se guardan como trozos en orden.
pub(super) struct MrzFields<'a> {
    pub(super) code: &'a str,
    pub(super) issuer: &'a str,
    pub(super) name: &'a str,
    pub(super) number: LongNumber<'a>,
    pub(super) nationality: &'a str,
    pub(super) birth: Checked<'a>,
    pub(super) sex: char,
    pub(super) expiry: Checked<'a>,
    /// Datos opcionales fuera del campo del que [`LongNumber`] toma la continuación.
    pub(super) extra_optional: &'a str,
    /// Dígito de los datos opcionales (solo TD3).
    pub(super) optional_check: Option<u8>,
    pub(super) composite: [&'a str; 4],
    pub(super) composite_check: u8,
}

/// Campo seguido de su carácter de control.
#[derive(Clone, Copy)]
pub(super) struct Checked<'a> {
    value: &'a str,
    check: u8,
}

impl<'a> Checked<'a> {
    /// `text` es el campo con su carácter de control al final.
    pub(super) fn new(text: &'a str) -> Self {
        let (value, check) = split_last(text);
        Self { value, check }
    }

    fn is_unknown_date(self) -> bool {
        self.value == UNKNOWN_DATE
    }

    /// Fecha AAMMDD válida, o desconocida (`<<<<<<` con dígito `<` o `0`).
    fn is_date(self) -> bool {
        if self.is_unknown_date() {
            return is_empty_check(self.check);
        }
        is_digits(self.value, 6..=6)
            && check_date(2000, number(&self.value[2..4]), number(&self.value[4..6]))
    }

    /// Como [`is_date`](Self::is_date), o con el año, el mes o el día desconocidos (`<<`), que
    /// solo se admiten en el nacimiento (Doc 9303-3, 4.8).
    fn is_birth_date(self) -> bool {
        if self.is_unknown_date() || !self.value.contains(UNKNOWN_PART) {
            return self.is_date();
        }
        let part = |start: usize| match &self.value[start..start + 2] {
            UNKNOWN_PART => Some(1),
            digits => is_digits(digits, 2..=2).then(|| number(digits)),
        };
        // Sin mes se admite cualquier día hasta 31, como en enero.
        matches!(
            (part(0), part(2), part(4)),
            (Some(_), Some(month), Some(day)) if check_date(2000, month, day)
        )
    }

    fn date_matches(self) -> bool {
        self.is_unknown_date() || matches(&[self.value], self.check)
    }

    fn to_date(self) -> Option<String> {
        (!self.is_unknown_date()).then(|| self.value.to_owned())
    }
}

/// Número de documento. Con más de nueve caracteres, la posición de su dígito lleva `<` y el
/// resto del número y su dígito van al inicio de los datos opcionales.
pub(super) struct LongNumber<'a> {
    parts: [&'a str; 2],
    check: u8,
    optional: &'a str,
}

impl<'a> LongNumber<'a> {
    pub(super) fn new(field: Checked<'a>, optional: &'a str) -> Self {
        let head_length = optional.find('<').unwrap_or(optional.len());
        if field.check != b'<' || head_length == 0 {
            return Self::short(field, optional);
        }

        let (head, optional) = optional.split_at(head_length);
        let (continuation, check) = split_last(head);
        Self {
            parts: [field.value, continuation],
            check,
            optional,
        }
    }

    /// Número que nunca continúa en los datos opcionales (TD3).
    pub(super) fn short(field: Checked<'a>, optional: &'a str) -> Self {
        Self {
            parts: [field.value, ""],
            check: field.check,
            optional,
        }
    }
}

impl MrzFields<'_> {
    pub(super) fn check(&self, document_codes: &[u8]) -> Result<(), ValidationError> {
        if !self.has_valid_components(document_codes) {
            return Err(ValidationError::Component);
        }
        if !self.has_valid_check_digits() {
            return Err(ValidationError::Checksum);
        }
        Ok(())
    }

    fn has_valid_components(&self, document_codes: &[u8]) -> bool {
        let has_valid_code = matches!(
            self.code.as_bytes(),
            [first, second] if document_codes.contains(first) && is_letter_or_filler(*second)
        );

        has_valid_code
            && self.issuer.bytes().all(is_letter_or_filler)
            && self.nationality.bytes().all(is_letter_or_filler)
            && !self.name.starts_with('<')
            && self.name.bytes().all(is_letter_or_filler)
            && matches!(self.sex, 'M' | 'F' | 'X' | '<')
            && self.birth.is_birth_date()
            && self.expiry.is_date()
    }

    fn has_valid_check_digits(&self) -> bool {
        matches(&self.number.parts, self.number.check)
            && self.birth.date_matches()
            && self.expiry.date_matches()
            && self.optional_check.is_none_or(|check| {
                let optional = self.number.optional;
                if optional.bytes().all(|b| b == b'<') {
                    is_empty_check(check)
                } else {
                    matches(&[optional], check)
                }
            })
            && matches(&self.composite, self.composite_check)
    }

    pub(super) fn to_data(&self) -> MrzData {
        let name = without_filler(self.name);
        let (surname, given_names) = name.split_once("<<").unwrap_or((name, ""));

        MrzData {
            document_code: without_filler(self.code).to_owned(),
            issuing_state: without_filler(self.issuer).to_owned(),
            surname: with_spaces(surname),
            given_names: with_spaces(given_names),
            document_number: without_filler(&self.number.parts.concat()).to_owned(),
            nationality: without_filler(self.nationality).to_owned(),
            birth_date: self.birth.to_date(),
            sex: Some(self.sex).filter(|&sex| sex != '<'),
            expiry_date: self.expiry.to_date(),
            optional_data: without_filler(&[self.number.optional, self.extra_optional].concat())
                .to_owned(),
        }
    }
}

fn split_last(text: &str) -> (&str, u8) {
    let (rest, last) = text.split_at(text.len().saturating_sub(1));
    (rest, last.bytes().next().unwrap_or(b'<'))
}

fn matches(parts: &[&str], check: u8) -> bool {
    check_digit_of(parts) + b'0' == check
}

/// Con un campo vacío (todo `<`), el dígito puede ser `<` o `0`.
fn is_empty_check(check: u8) -> bool {
    matches!(check, b'<' | b'0')
}

fn is_letter_or_filler(byte: u8) -> bool {
    matches!(byte, b'A'..=b'Z' | b'<')
}

fn without_filler(text: &str) -> &str {
    text.trim_end_matches('<')
}

fn with_spaces(name: &str) -> String {
    name.trim_matches('<').replace('<', " ")
}
