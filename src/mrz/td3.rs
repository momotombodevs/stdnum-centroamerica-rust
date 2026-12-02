use super::fields::{Checked, LongNumber, MrzFields};
use super::{Layout, impl_mrz_document};

/// MRZ de pasaporte (TD3): 2 líneas de 44 caracteres. ICAO Doc 9303, parte 4. Nivel: completa.
///
/// ```
/// use stdnum_centroamerica::{Parse, mrz};
///
/// let data = mrz::Td3
///     .parse("P<UTOERIKSSON<<ANNA<MARIA<<<<<<<<<<<<<<<<<<<\nL898902C36UTO7408122F1204159ZE184226B<<<<<10")
///     .unwrap();
///
/// assert_eq!(data.surname, "ERIKSSON");
/// assert_eq!(data.document_number, "L898902C3");
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Td3;

const LAYOUT: Layout = Layout {
    line_length: 44,
    lines: 2,
    document_codes: b"P",
    fields,
};

fn fields(compact: &str) -> MrzFields<'_> {
    let (l1, l2) = compact.split_at(44);

    MrzFields {
        code: &l1[..2],
        issuer: &l1[2..5],
        name: &l1[5..],
        number: LongNumber::short(Checked::new(&l2[..10]), &l2[28..42]),
        nationality: &l2[10..13],
        birth: Checked::new(&l2[13..20]),
        sex: char::from(l2.as_bytes()[20]),
        expiry: Checked::new(&l2[21..28]),
        extra_optional: "",
        optional_check: Some(l2.as_bytes()[42]),
        composite: [&l2[..10], &l2[13..20], &l2[21..43], ""],
        composite_check: l2.as_bytes()[43],
    }
}

impl_mrz_document!(Td3);

#[cfg(feature = "generate")]
impl crate::Generate for Td3 {
    fn generate(&self) -> String {
        let holder = super::sample::Holder::random();
        let optional = if crate::random::pick(&[true, false]) {
            let digits = format!("{:<<14}", crate::random::digits(9));
            let check = super::check_digit(&digits);
            format!("{digits}{check}")
        } else {
            "<".repeat(15)
        };
        let draft = format!(
            "P<UTO{:<<39}{}UTO{}{}{}{optional}<",
            holder.name, holder.number, holder.birth, holder.sex, holder.expiry,
        );
        LAYOUT.with_composite(draft, 87)
    }
}
