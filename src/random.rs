use rand::distr::uniform::{SampleRange, SampleUniform};

pub(crate) fn between<T: SampleUniform>(range: impl SampleRange<T>) -> T {
    rand::random_range(range)
}

pub(crate) fn pick<T: Copy>(options: &[T]) -> T {
    options[between(0..options.len())]
}

pub(crate) fn digits(length: usize) -> String {
    (0..length)
        .map(|_| char::from(between(b'0'..=b'9')))
        .collect()
}

/// `length` dígitos, al menos uno, sin cero inicial.
pub(crate) fn digits_without_leading_zero(length: usize) -> String {
    format!("{}{}", between(1..=9), digits(length - 1))
}
