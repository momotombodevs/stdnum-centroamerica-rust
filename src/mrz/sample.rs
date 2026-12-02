use super::{Layout, check_digit, check_digit_of};
use crate::random::{between, pick};

/// Sin I ni O, que se confunden con 1 y 0.
const NUMBER_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ0123456789";

const NAMES: [&str; 3] = ["ERIKSSON<<ANNA<MARIA", "SAMPLE<<JOHN", "EXAMPLE<<JANE<ROE"];

/// Titular ficticio; número y fechas llevan ya su dígito de control.
pub(super) struct Holder {
    pub(super) number: String,
    pub(super) birth: String,
    pub(super) sex: char,
    pub(super) expiry: String,
    pub(super) name: &'static str,
}

impl Holder {
    pub(super) fn random() -> Self {
        let number = (0..9).map(|_| char::from(pick(NUMBER_ALPHABET))).collect();
        Self {
            number: with_check_digit(number),
            birth: random_date(50, 99),
            sex: pick(&['M', 'F', '<']),
            expiry: random_date(27, 40),
            name: pick(&NAMES),
        }
    }
}

fn random_date(first_year: u8, last_year: u8) -> String {
    with_check_digit(format!(
        "{:02}{:02}{:02}",
        between(first_year..=last_year),
        between(1..=12),
        between(1..=28),
    ))
}

fn with_check_digit(mut field: String) -> String {
    field.push(char::from(b'0' + check_digit(&field)));
    field
}

impl Layout {
    /// Pone el dígito compuesto en la posición `at` de una MRZ que tiene `<` en su lugar.
    pub(super) fn with_composite(&self, mut draft: String, at: usize) -> String {
        let digit = check_digit_of(&(self.fields)(&draft).composite);
        draft.replace_range(at..=at, &digit.to_string());
        draft
    }
}
