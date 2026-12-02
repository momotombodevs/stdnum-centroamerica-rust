use std::ops::RangeInclusive;
use std::str::FromStr;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::ValidationError;

pub(crate) fn is_digits(text: &str, lengths: RangeInclusive<usize>) -> bool {
    lengths.contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit())
}

/// Exige solo dígitos ASCII y una longitud dentro de `lengths`.
pub(crate) fn require_digits(
    compact: &str,
    lengths: RangeInclusive<usize>,
) -> Result<(), ValidationError> {
    if is_digits(compact, lengths) {
        Ok(())
    } else {
        Err(ValidationError::Format)
    }
}

/// Como [`require_digits`], sin cero inicial.
pub(crate) fn require_digits_without_leading_zero(
    compact: &str,
    lengths: RangeInclusive<usize>,
) -> Result<(), ValidationError> {
    if compact.starts_with('0') {
        return Err(ValidationError::Format);
    }
    require_digits(compact, lengths)
}

/// Valor de un texto que ya se sabe formado por dígitos y que cabe en `T`.
pub(crate) fn number<T: FromStr + Default>(digits: &str) -> T {
    digits.parse().unwrap_or_default()
}

/// Suma dígito × peso, de izquierda a derecha, hasta agotar el más corto de los dos.
pub(crate) fn weighted_sum(digits: &str, weights: impl IntoIterator<Item = u32>) -> u32 {
    digits
        .bytes()
        .zip(weights)
        .map(|(digit, weight)| u32::from(digit - b'0') * weight)
        .sum()
}

pub(crate) fn check_date(year: u16, month: u8, day: u8) -> bool {
    let is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&day)
}

/// Fecha actual en UTC: (año, mes, día).
pub(crate) fn today() -> (u16, u8, u8) {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    civil_from_days(seconds / 86_400)
}

/// Algoritmo `civil_from_days` de Howard Hinnant, para días desde 1970-01-01:
/// <https://howardhinnant.github.io/date_algorithms.html#civil_from_days>
fn civil_from_days(days: u64) -> (u16, u8, u8) {
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);

    (
        u16::try_from(year).unwrap_or(u16::MAX),
        u8::try_from(month).unwrap_or_default(),
        u8::try_from(day).unwrap_or_default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_days_since_1970_to_civil_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        assert_eq!(civil_from_days(11_017), (2000, 3, 1));
        assert_eq!(civil_from_days(20_453), (2025, 12, 31));
        assert_eq!(civil_from_days(20_454), (2026, 1, 1));
    }

    #[test]
    fn february_29_only_exists_in_leap_years() {
        assert!(check_date(2000, 2, 29));
        assert!(check_date(2024, 2, 29));
        assert!(!check_date(1900, 2, 29));
        assert!(!check_date(2001, 2, 29));
    }

    #[test]
    fn rejects_months_and_days_out_of_range() {
        assert!(check_date(2000, 12, 31));
        assert!(!check_date(2000, 0, 1));
        assert!(!check_date(2000, 13, 1));
        assert!(!check_date(2000, 1, 0));
        assert!(!check_date(2000, 4, 31));
    }
}
