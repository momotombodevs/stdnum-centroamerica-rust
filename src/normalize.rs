const fn is_space(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t'
            | '\n'
            | '\r'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{00A0}'
            | '\u{2007}'
            | '\u{2009}'
            | '\u{202F}'
    )
}

const fn is_invisible(c: char) -> bool {
    matches!(c, '\u{00AD}' | '\u{200B}' | '\u{FEFF}')
}

const fn is_dash(c: char) -> bool {
    matches!(c, '-' | '\u{2010}'..='\u{2015}' | '\u{2212}')
}

pub(crate) fn compact(number: &str) -> String {
    let mut compact = String::with_capacity(number.len());
    compact.extend(
        number
            .chars()
            .filter(|&c| !is_space(c) && !is_invisible(c) && !is_dash(c))
            .map(|c| c.to_ascii_uppercase()),
    );
    compact
}

/// Forma canónica de Panamá: mayúsculas, con un solo guion entre grupos.
pub(crate) fn with_single_dashes(number: &str) -> String {
    // trim() de PHP también quita \0 en los extremos.
    let trimmed = number.trim_matches(|c| is_space(c) || is_invisible(c) || c == '\0');

    let mut normalized = String::with_capacity(trimmed.len());
    for c in trimmed.chars().filter(|&c| !is_invisible(c)) {
        if !is_space(c) && !is_dash(c) {
            normalized.push(c.to_ascii_uppercase());
        } else if !normalized.ends_with('-') {
            normalized.push('-');
        }
    }
    normalized
}

/// Agrupa un número compacto; sin cambios si la longitud en bytes no coincide con `sizes`
/// o si un corte partiría un carácter.
pub(crate) fn group(compact: String, sizes: &[usize], separator: char) -> String {
    if compact.len() != sizes.iter().sum::<usize>() {
        return compact;
    }

    let mut grouped = String::with_capacity(compact.len() + sizes.len());
    let mut rest = compact.as_str();
    for &size in sizes {
        let Some((part, tail)) = rest.split_at_checked(size) else {
            return compact;
        };
        if !grouped.is_empty() {
            grouped.push(separator);
        }
        grouped.push_str(part);
        rest = tail;
    }
    grouped
}

/// Separa con un guion el último carácter (verificador) de un número compacto.
pub(crate) fn group_last(mut compact: String) -> String {
    let last = compact.len().saturating_sub(1);
    if last > 0 && compact.is_char_boundary(last) {
        compact.insert(last, '-');
    }
    compact
}
