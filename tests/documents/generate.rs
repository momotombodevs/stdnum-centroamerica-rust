use std::collections::HashSet;

use stdnum_centroamerica::{self as stdnum, Document, Generate, Options, Parse, gt};

#[test]
fn generated_numbers_are_valid_and_vary() {
    for key in stdnum::keys() {
        let document = stdnum::by_key(key).unwrap();
        let numbers: HashSet<_> = (0..1_000).map(|_| document.generate()).collect();

        assert!(numbers.len() > 1, "{key}");
        for number in numbers {
            assert_eq!(document.validate(&number), Ok(()), "{key} {number}");
            if let Ok(parsed) = document.parse(&number) {
                assert!(parsed.is_some(), "{key} {number}");
            }
        }
    }
}

#[test]
fn generated_cedulas_pass_the_strict_options() {
    let options = Options::new().strict_letter(true).strict_municipality(true);
    let strict = stdnum::by_key_with("ni.cedula", options).unwrap();
    for _ in 0..1_000 {
        let number = stdnum::generate("ni.cedula").unwrap();
        assert!(strict.is_valid(&number), "{number}");
    }
}

#[test]
fn generated_dpis_cover_every_department() {
    let dpi = gt::Dpi::default();
    let departments: HashSet<_> = (0..5_000)
        .filter_map(|_| dpi.parse(&dpi.generate()))
        .map(|data| data.department_code)
        .collect();
    assert_eq!(departments, (1..=22).collect());
}
