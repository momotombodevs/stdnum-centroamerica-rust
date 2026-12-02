use super::fields::{Checked, LongNumber, MrzFields};
use super::{Layout, impl_mrz_document};

/// MRZ de documento de identidad TD2: 2 líneas de 36 caracteres. ICAO Doc 9303, parte 6.
/// Nivel: completa.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Td2;

const LAYOUT: Layout = Layout {
    line_length: 36,
    lines: 2,
    document_codes: b"ACI",
    fields,
};

fn fields(compact: &str) -> MrzFields<'_> {
    let (l1, l2) = compact.split_at(36);

    MrzFields {
        code: &l1[..2],
        issuer: &l1[2..5],
        name: &l1[5..],
        number: LongNumber::new(Checked::new(&l2[..10]), &l2[28..35]),
        nationality: &l2[10..13],
        birth: Checked::new(&l2[13..20]),
        sex: char::from(l2.as_bytes()[20]),
        expiry: Checked::new(&l2[21..28]),
        extra_optional: "",
        optional_check: None,
        composite: [&l2[..10], &l2[13..20], &l2[21..35], ""],
        composite_check: l2.as_bytes()[35],
    }
}

impl_mrz_document!(Td2);

#[cfg(feature = "generate")]
impl crate::Generate for Td2 {
    fn generate(&self) -> String {
        let holder = super::sample::Holder::random();
        let draft = format!(
            "I<UTO{:<<31}{}UTO{}{}{}{:<<8}",
            holder.name, holder.number, holder.birth, holder.sex, holder.expiry, "",
        );
        LAYOUT.with_composite(draft, 71)
    }
}
