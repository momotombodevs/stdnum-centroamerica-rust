use stdnum_centroamerica::{
    self as stdnum, Document, DocumentError, Level, Options, Parsed, ValidationError, ni, sv,
};

fn options_error(key: &str, options: Options) -> String {
    stdnum::by_key_with(key, options).unwrap_err().to_string()
}

#[test]
fn keys_ignore_case() {
    assert_eq!(stdnum::is_valid("NI.Cedula", "001-010190-0001N"), Ok(true));
    assert_eq!(
        stdnum::validate("GT.NIT", "576937-1"),
        Ok(Err(ValidationError::Checksum))
    );
    assert_eq!(stdnum::format("sv.DUI", "123456784").unwrap(), "12345678-4");
    assert_eq!(
        stdnum::compact("sv.dui", "12345678-4").unwrap(),
        "123456784"
    );
}

#[test]
fn an_unknown_key_is_an_error() {
    let error = stdnum::is_valid("XX.nada", "1").unwrap_err();
    assert_eq!(error, DocumentError::UnknownDocument("xx.nada".into()));
    assert_eq!(error.to_string(), "Documento no soportado: xx.nada");
}

#[test]
fn describes_every_document_in_the_php_order() {
    let expected = [
        "gt.nit",
        "gt.dpi",
        "sv.dui",
        "sv.nit",
        "sv.nrc",
        "hn.identidad",
        "hn.rtn",
        "ni.cedula",
        "ni.ruc",
        "cr.cedula_fisica",
        "cr.cedula_juridica",
        "cr.dimex",
        "cr.nite",
        "pa.cedula",
        "pa.ruc",
        "mrz.td3",
        "mrz.td1",
        "mrz.td2",
    ];
    assert_eq!(stdnum::keys(), expected);
    assert!(stdnum::describe().iter().map(|info| info.key).eq(expected));
    for info in stdnum::describe() {
        assert_eq!(stdnum::by_key(info.key).unwrap().info(), info);
    }
}

#[test]
fn the_readme_table_matches_the_catalog() {
    let readme = include_str!("../../README.md");
    for info in stdnum::describe() {
        let level = match info.level {
            Level::Complete => "completa",
            Level::Format => "formato",
            other => panic!("{other:?} no está en la tabla del README"),
        };
        let row = format!("| {} | `{}` | {level}", info.name, info.key);
        assert!(readme.contains(&row), "{row}");
    }
}

#[test]
fn options_reach_the_document() {
    let strict_letter = Options::new().strict_letter(true);
    let strict_cedula = ni::Cedula {
        strict_letter: true,
        ..Default::default()
    };
    let wrong_letter = "001-010190-0001A";

    assert_eq!(stdnum::validate("ni.cedula", wrong_letter), Ok(Ok(())));
    assert_eq!(
        stdnum::validate_with("ni.cedula", wrong_letter, strict_letter),
        Ok(Err(ValidationError::Checksum))
    );
    assert_eq!(
        stdnum::validate_with("ni.ruc", wrong_letter, Options::new().cedula(strict_cedula)),
        Ok(Err(ValidationError::Checksum))
    );
    assert_eq!(
        stdnum::validate_with("sv.nit", "12345678-4", Options::new().dui(sv::Dui)),
        Ok(Ok(()))
    );
}

#[test]
fn unsupported_options_are_reported_like_php() {
    let strict_letter = Options::new().strict_letter(true);

    assert_eq!(
        options_error("gt.nit", strict_letter),
        "Opciones no soportadas por gt.nit: strictLetter. Acepta: ninguna"
    );
    assert_eq!(
        options_error("ni.ruc", strict_letter),
        "Opciones no soportadas por ni.ruc: strictLetter. Acepta: cedula"
    );
    assert_eq!(
        options_error("ni.cedula", strict_letter.dui(sv::Dui)),
        "Opciones no soportadas por ni.cedula: dui. Acepta: strictMunicipality, strictLetter"
    );
}

#[test]
fn parses_only_documents_with_components() {
    let parsed = stdnum::parse("gt.dpi", "1234 56789 0101").unwrap();
    let Some(Parsed::GtDpi(data)) = parsed else {
        panic!("{parsed:?}");
    };
    assert_eq!(data.serial, "12345678");
    assert_eq!((data.department_code, data.municipality_code), (1, 1));
    assert_eq!(stdnum::parse("gt.dpi", "1234567880101"), Ok(None));
    assert_eq!(
        stdnum::parse("gt.nit", "576937-K").unwrap_err().to_string(),
        "El documento gt.nit no tiene componentes que leer"
    );
}

#[test]
fn birth_year_candidates_skip_future_and_impossible_dates() {
    let candidates = |number: &str, today| match stdnum::parse("ni.cedula", number) {
        Ok(Some(Parsed::NiCedula(data))) => data.birth_year_candidates(Some(today)),
        other => panic!("{other:?}"),
    };

    assert_eq!(candidates("001-010190-0001N", (2026, 10, 20)), [1990]);
    assert_eq!(candidates("001-010190-0001N", (2100, 12, 31)), [1990, 2090]);
    assert_eq!(candidates("001-150620-0001A", (2020, 1, 1)), [1920]);
    assert_eq!(candidates("001-150620-0001A", (2020, 6, 15)), [1920, 2020]);
    assert_eq!(candidates("001-290200-0001A", (2026, 10, 20)), [2000]);
    assert!(candidates("001-290201-0001A", (2026, 10, 20)).is_empty());
}

#[test]
fn never_panics_on_arbitrary_text() {
    let fragments = [
        "", "é", "0", "9", "K", "<", "-", " ", "\0", "ñ12", "PE-", "0000", "١٢٣", "🦀", "8-",
    ];
    for key in stdnum::keys() {
        let document = stdnum::by_key(key).unwrap();
        for a in fragments {
            for b in fragments {
                for repetitions in 0..=45 {
                    let text = format!("{a}{}{a}", b.repeat(repetitions));
                    let _ = document.validate(&text);
                    let _ = document.format(&text);
                    let _ = document.parse(&text);
                }
            }
        }
    }
}
