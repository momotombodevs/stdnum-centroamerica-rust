//! División político-administrativa de Honduras: 18 departamentos, 298 municipios.
//! El código de 4 dígitos es departamento (2) + municipio (2, correlativo 01..n).
//!
//! Conteos contrastados el 2026-10-19 con el INE (Censo 2013, tomos municipales): las
//! listas "División política y códigos municipales" de cada departamento y la numeración
//! de los 298 tomos (p. ej. Villeda Morales 09-06, San Francisco de Opalaca 10-17).
//! Base legal del código: Ley del RNP (Decreto 62-2004), arts. 99-100.

/// Cantidad de municipios; el índice es el departamento - 1.
pub(crate) const MUNICIPIOS_POR_DEPARTAMENTO: [u8; 18] = [
    8,  // Atlántida
    10, // Colón
    21, // Comayagua
    23, // Copán
    12, // Cortés
    16, // Choluteca
    19, // El Paraíso
    28, // Francisco Morazán
    6,  // Gracias a Dios
    17, // Intibucá
    4,  // Islas de la Bahía
    19, // La Paz
    28, // Lempira
    16, // Ocotepeque
    23, // Olancho
    28, // Santa Bárbara
    9,  // Valle
    11, // Yoro
];

/// Códigos especiales oficiales (Reglamento de la Ley del RNP, Acuerdo 73):
/// 0880 doble nacionalidad (art. 153) y 0890 naturalizados (art. 150).
/// El RNP puede crear otros "en casos debidamente justificados" (Ley, art. 100).
pub(crate) const SPECIAL_CODES: [&str; 2] = ["0880", "0890"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn municipalities_add_up_to_the_official_total() {
        let total: u16 = MUNICIPIOS_POR_DEPARTAMENTO
            .iter()
            .copied()
            .map(u16::from)
            .sum();
        assert_eq!(total, 298);
    }
}
