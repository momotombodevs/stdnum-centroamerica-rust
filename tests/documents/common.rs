use stdnum_centroamerica::Document;

use crate::support::fixtures;

const DASHES: [char; 7] = [
    '\u{2010}', '\u{2011}', '\u{2012}', '\u{2013}', '\u{2014}', '\u{2015}', '\u{2212}',
];
const SPACES: [char; 4] = ['\u{00A0}', '\u{2007}', '\u{2009}', '\u{202F}'];
const UNSUPPORTED: [char; 8] = [
    '.', '/', '_', '\u{3000}', '\u{FF0D}', '\u{2060}', '\u{00B7}', 'é',
];

fn for_each_valid(check: impl Fn(&str, &dyn Document, &str)) {
    for (key, fixture) in fixtures() {
        for case in fixture.cases.iter().filter(|case| case.valid) {
            check(key, &case.document(key), &case.input);
        }
    }
}

#[test]
fn ignores_case_and_surrounding_spaces() {
    for_each_valid(|key, document, number| {
        assert!(
            document.is_valid(&number.to_ascii_lowercase()),
            "{key} {number:?}"
        );
        assert!(
            document.is_valid(&format!(" \t{number}\n ")),
            "{key} {number:?}"
        );
    });
}

#[test]
fn accepts_unicode_dashes_spaces_and_invisible_characters() {
    for_each_valid(|key, document, number| {
        let formatted = document.format(number);
        for dash in DASHES {
            let pasted = formatted.replace('-', &dash.to_string());
            assert!(document.is_valid(&pasted), "{key} {pasted:?}");
        }
        for space in SPACES {
            let pasted = format!(
                "{space}{}{space}",
                formatted.replace(' ', &space.to_string())
            );
            assert!(document.is_valid(&pasted), "{key} {pasted:?}");
        }
        let pasted = format!("\u{FEFF}{formatted}\u{200B}\u{00AD}");
        assert!(document.is_valid(&pasted), "{key} {pasted:?}");
    });
}

#[test]
fn rejects_unsupported_separators() {
    for_each_valid(|key, document, number| {
        for separator in UNSUPPORTED {
            let mut altered = document.compact(number);
            altered.insert(1, separator);
            assert!(!document.is_valid(&altered), "{key} {altered:?}");
        }
    });
}

#[test]
fn formatting_keeps_a_number_valid() {
    for_each_valid(|key, document, number| {
        assert!(
            document.is_valid(&document.format(number)),
            "{key} {number:?}"
        );
    });
}

#[test]
fn format_and_compact_are_idempotent() {
    for_each_valid(|key, document, number| {
        let formatted = document.format(number);
        let compact = document.compact(number);
        assert_eq!(document.format(&formatted), formatted, "{key} {number:?}");
        assert_eq!(document.compact(&compact), compact, "{key} {number:?}");
    });
}
