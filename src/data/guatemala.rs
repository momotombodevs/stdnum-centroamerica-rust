//! División político-administrativa de Guatemala: 22 departamentos, 340 municipios.
//! En el CUI, los dos últimos pares de dígitos son el departamento (01-22) y el municipio
//! de nacimiento; la Ley del RENAP (Decreto 90-2005) deja los códigos al Directorio, que no
//! publica la tabla. Se asume que son los códigos geográficos del INE, como hacen las
//! implementaciones abiertas (cui-gt). Todo CUI lleva un municipio real: los nacidos en el
//! extranjero, el de Guatemala (0101); naturalizados y extranjeros domiciliados, el de su
//! inscripción (Acuerdo de Directorio 59-2014, art. 5).
//!
//! Contrastado el 2026-11-17: los códigos del INE (Censo 2018, vía City Population) van
//! del 01 al último de cada departamento sin huecos, suman 340 e incluyen Sipacate (0514,
//! 2015) y Petatán (1333, 2015). Wikipedia da los mismos conteos; cui-gt tiene 32 en
//! Huehuetenango porque omite Petatán.

/// Cantidad de municipios; el índice es el departamento - 1.
pub(crate) const MUNICIPIOS_POR_DEPARTAMENTO: [u8; 22] = [
    17, // Guatemala
    8,  // El Progreso
    16, // Sacatepéquez
    16, // Chimaltenango
    14, // Escuintla
    14, // Santa Rosa
    19, // Sololá
    8,  // Totonicapán
    24, // Quetzaltenango
    21, // Suchitepéquez
    9,  // Retalhuleu
    30, // San Marcos
    33, // Huehuetenango
    21, // Quiché
    8,  // Baja Verapaz
    17, // Alta Verapaz
    14, // Petén
    5,  // Izabal
    11, // Zacapa
    11, // Chiquimula
    7,  // Jalapa
    17, // Jutiapa
];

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
        assert_eq!(total, 340);
    }
}
