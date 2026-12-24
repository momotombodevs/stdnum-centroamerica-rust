use stdnum_centroamerica::mrz::{Td1, Td2, Td3, check_digit};
use stdnum_centroamerica::{Document, Parse, ValidationError};

const TD3_NAME_LINE: &str = "P<UTOERIKSSON<<ANNA<MARIA<<<<<<<<<<<<<<<<<<<";
const LONG_NUMBER: &str = "ABC123456789";

fn td3_with_birth(birth_and_check: &str) -> String {
    let l2 = format!("L898902C36UTO{birth_and_check}F1204159ZE184226B<<<<<1");
    let composite = check_digit(&[&l2[..10], &l2[13..20], &l2[21..43]].concat());
    format!("{TD3_NAME_LINE}{l2}{composite}")
}

fn td1(number_area: &str) -> String {
    let l1 = format!("{:<<30}", format!("I<UTO{number_area}"));
    let l2 = "7408122F1204159UTO<<<<<<<<<<<";
    let composite = check_digit(&[&l1[5..], &l2[..7], &l2[8..15], &l2[18..]].concat());
    format!("{l1}{l2}{composite}{:<<30}", "ERIKSSON<<ANNA")
}

#[test]
fn check_digit_follows_the_icao_examples() {
    assert_eq!(check_digit("L898902C3"), 6);
    assert_eq!(check_digit("740812"), 2);
    assert_eq!(check_digit("<<<<<<"), 0);
}

#[test]
fn an_unknown_birth_date_takes_a_filler_or_zero_as_check_digit() {
    for check in ['<', '0'] {
        let data = Td3.parse(&td3_with_birth(&format!("<<<<<<{check}")));
        assert_eq!(data.expect("valid").birth_date, None);
    }
    assert_eq!(
        Td3.validate(&td3_with_birth("<<<<<<5")),
        Err(ValidationError::Component)
    );
}

#[test]
fn part_of_the_birth_date_can_be_unknown() {
    for birth in ["7408<<", "74<<<<", "74<<12", "<<0812", "<<08<<", "<<<<31"] {
        let mrz = td3_with_birth(&format!("{birth}{}", check_digit(birth)));
        let data = Td3.parse(&mrz).expect(birth);
        assert_eq!(data.birth_date.as_deref(), Some(birth));
    }
}

#[test]
fn an_impossible_partial_birth_date_is_a_component_error() {
    for birth in [
        "7413<<", "7400<<", "74<<32", "74<<00", "<<0230", "74081<", "7408<1", "7<0812", "<<<<<1",
    ] {
        let mrz = td3_with_birth(&format!("{birth}{}", check_digit(birth)));
        assert_eq!(
            Td3.validate(&mrz),
            Err(ValidationError::Component),
            "{birth}"
        );
    }
}

#[test]
fn a_partial_birth_date_needs_its_own_check_digit() {
    // Solo una fecha toda desconocida puede llevar `<` como dígito.
    for check in ['<', '0'] {
        assert_eq!(
            Td3.validate(&td3_with_birth(&format!("7408<<{check}"))),
            Err(ValidationError::Checksum)
        );
    }
}

#[test]
fn td1_document_number_can_continue_in_the_optional_data() {
    let right = check_digit(LONG_NUMBER);
    let mrz = td1(&format!("ABC123456<789{right}"));
    let data = Td1.parse(&mrz).expect("valid");
    assert_eq!(data.document_number, LONG_NUMBER);
    assert_eq!(data.optional_data, "");

    let wrong = (right + 1) % 10;
    assert_eq!(
        Td1.validate(&td1(&format!("ABC123456<789{wrong}"))),
        Err(ValidationError::Checksum)
    );
}

#[test]
fn a_nine_character_number_cannot_omit_its_check_digit() {
    assert_eq!(
        Td1.validate(&td1("D23145890<")),
        Err(ValidationError::Checksum)
    );
}

#[test]
fn td2_document_number_can_continue_in_the_optional_data() {
    let check = check_digit(LONG_NUMBER);
    let l2 = format!("ABC123456<UTO7408122F1204159789{check}<<<");
    let composite = check_digit(&[&l2[..10], &l2[13..20], &l2[21..35]].concat());
    let mrz = format!("{:<<36}{l2}{composite}", "I<UTOERIKSSON<<ANNA");

    assert_eq!(Td2.parse(&mrz).expect("valid").document_number, LONG_NUMBER);
}

#[test]
fn a_name_without_surname_is_a_component_error() {
    let mrz = td3_with_birth("7408122").replace(&TD3_NAME_LINE[5..], &"<".repeat(39));
    assert_eq!(Td3.validate(&mrz), Err(ValidationError::Component));
}
