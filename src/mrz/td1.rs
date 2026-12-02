use super::fields::{Checked, LongNumber, MrzFields};
use super::{Layout, impl_mrz_document};

/// MRZ de cédula o tarjeta de identidad (TD1): 3 líneas de 30 caracteres. ICAO Doc 9303,
/// parte 5. Nivel: completa.
///
/// Acepta también el tipo `P` de las tarjetas pasaporte con este formato.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Td1;

const LAYOUT: Layout = Layout {
    line_length: 30,
    lines: 3,
    document_codes: b"ACIP",
    fields,
};

fn fields(compact: &str) -> MrzFields<'_> {
    let (l1, rest) = compact.split_at(30);
    let (l2, name) = rest.split_at(30);

    MrzFields {
        code: &l1[..2],
        issuer: &l1[2..5],
        name,
        number: LongNumber::new(Checked::new(&l1[5..15]), &l1[15..]),
        nationality: &l2[15..18],
        birth: Checked::new(&l2[..7]),
        sex: char::from(l2.as_bytes()[7]),
        expiry: Checked::new(&l2[8..15]),
        extra_optional: &l2[18..29],
        optional_check: None,
        composite: [&l1[5..], &l2[..7], &l2[8..15], &l2[18..29]],
        composite_check: l2.as_bytes()[29],
    }
}

impl_mrz_document!(Td1);

#[cfg(feature = "generate")]
impl crate::Generate for Td1 {
    fn generate(&self) -> String {
        let holder = super::sample::Holder::random();
        let draft = format!(
            "I<UTO{}{:<<15}{}{}{}UTO{:<<12}{:<<30}",
            holder.number, "", holder.birth, holder.sex, holder.expiry, "", holder.name,
        );
        LAYOUT.with_composite(draft, 59)
    }
}
