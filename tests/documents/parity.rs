use serde_json::{Value, json};
use stdnum_centroamerica::{Document, DocumentError, Parsed, ValidationError, pa, sv};

use crate::support::{Case, fixtures};

#[test]
fn matches_php_for_every_fixture() {
    for (key, fixture) in fixtures() {
        let reference_date = parse_date(&fixture.reference_date);
        let cases = fixture.cases.iter();

        for case in cases.filter(|case| !depends_on_today(key, case, reference_date.0)) {
            let document = case.document(key);
            let input = &case.input;
            let error = document.validate(input).err().map(ValidationError::as_str);

            assert_eq!(error, case.error.as_deref(), "{key} validate {input:?}");
            assert_eq!(document.is_valid(input), case.valid, "{key} {input:?}");
            assert_eq!(document.compact(input), case.compact, "{key} {input:?}");
            assert_eq!(
                &document.format(input),
                case.format.as_ref().unwrap_or(&case.compact),
                "{key} format {input:?}"
            );

            let parsed = match document.parse(input) {
                Ok(Some(parsed)) => to_php_json(parsed, reference_date),
                Ok(None) | Err(DocumentError::NotParseable(_)) => Value::Null,
                Err(error) => panic!("{key}: {error}"),
            };
            assert_eq!(parsed, case.parse, "{key} parse {input:?}");
        }
    }
}

fn parse_date(date: &str) -> (u16, u8, u8) {
    let (year, rest) = date.split_once('-').unwrap();
    let (month, day) = rest.split_once('-').unwrap();
    (
        year.parse().unwrap(),
        month.parse().unwrap(),
        day.parse().unwrap(),
    )
}

fn depends_on_today(key: &str, case: &Case, reference_year: u16) -> bool {
    key == "hn.identidad"
        && case
            .compact
            .get(4..8)
            .and_then(|year| year.parse::<u16>().ok())
            .is_some_and(|year| (reference_year + 1..reference_year + 100).contains(&year))
}

fn to_php_json(parsed: Parsed, reference_date: (u16, u8, u8)) -> Value {
    match parsed {
        Parsed::GtDpi(data) => json!({
            "serial": data.serial,
            "departmentCode": data.department_code,
            "municipalityCode": data.municipality_code,
        }),
        Parsed::HnIdentidad(data) => json!({
            "departmentCode": data.department_code,
            "municipalityCode": data.municipality_code,
            "registrationYear": data.registration_year,
            "sequence": data.sequence,
            "specialCode": data.special_code,
        }),
        Parsed::NiCedula(data) => json!({
            "municipalityCode": data.municipality_code,
            "birthDay": data.birth_day,
            "birthMonth": data.birth_month,
            "birthYearTwoDigits": data.birth_year_two_digits,
            "sequence": data.sequence,
            "letter": data.letter,
            "isBornAbroad": data.is_born_abroad(),
            "birthYearCandidates": data.birth_year_candidates(Some(reference_date)),
        }),
        Parsed::PaCedula(data) => json!({
            "kind": format!("{:?}", data.kind),
            "provinceCode": data.province_code,
            "suffix": data.suffix,
            "volume": data.volume,
            "entry": data.entry,
        }),
        Parsed::Mrz(data) => json!({
            "documentCode": data.document_code,
            "issuingState": data.issuing_state,
            "surname": data.surname,
            "givenNames": data.given_names,
            "documentNumber": data.document_number,
            "nationality": data.nationality,
            "birthDate": data.birth_date,
            "sex": data.sex,
            "expiryDate": data.expiry_date,
            "optionalData": data.optional_data,
        }),
        other => panic!("{other:?}"),
    }
}

#[test]
fn sv_nit_changes_formula_after_sequence_100() {
    for number in ["06140505051001", "06140505051015"] {
        assert!(sv::Nit::default().is_valid(number), "{number}");
    }
}

#[test]
fn panama_trims_nul_bytes_only_at_the_ends() {
    assert_eq!(pa::Cedula.format("\0 8-926-1601 \0"), "8-926-1601");
    assert!(!pa::Cedula.is_valid("8-926\0-1601"));
}
