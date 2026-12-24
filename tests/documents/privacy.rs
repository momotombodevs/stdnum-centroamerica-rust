use stdnum_centroamerica::{AnyDocument, by_key};

/// El texto de `{:?}` acaba en registros y en los mensajes de `panic!`.
fn debug_of(key: &str, number: &str) -> String {
    let document: AnyDocument = by_key(key).unwrap();
    format!("{:?}", document.parse(number).unwrap().unwrap())
}

#[test]
fn debug_leaves_out_the_personal_data() {
    let td3 = "P<UTOERIKSSON<<ANNA<MARIA<<<<<<<<<<<<<<<<<<<\
               L898902C36UTO7408122F1204159ZE184226B<<<<<10";
    let mrz = debug_of("mrz.td3", td3);
    for personal in [
        "ERIKSSON",
        "ANNA",
        "L898902C3",
        "740812",
        "120415",
        "ZE184226B",
        "'F'",
    ] {
        assert!(!mrz.contains(personal), "{personal} en {mrz}");
    }
    assert!(mrz.contains("UTO"), "{mrz}");

    let nicaragua = debug_of("ni.cedula", "001-251075-0012S");
    for personal in ["25", "10", "75", "0012", "'S'"] {
        assert!(!nicaragua.contains(personal), "{personal} en {nicaragua}");
    }

    let honduras = debug_of("hn.identidad", "0801-1990-12345");
    for personal in ["1990", "12345"] {
        assert!(!honduras.contains(personal), "{personal} en {honduras}");
    }

    let panama = debug_of("pa.cedula", "8-442-445");
    for personal in ["442", "445"] {
        assert!(!panama.contains(personal), "{personal} en {panama}");
    }
}

#[test]
fn debug_leaves_out_the_serial_of_a_dpi() {
    for (key, fixture) in crate::support::fixtures() {
        if key != "gt.dpi" {
            continue;
        }
        for case in fixture.cases.iter().filter(|case| case.valid) {
            let digits: String = case.input.chars().filter(char::is_ascii_digit).collect();
            let parsed = case.document(key).parse(&case.input).unwrap().unwrap();
            assert!(!format!("{parsed:?}").contains(&digits[..8]));
        }
    }
}
