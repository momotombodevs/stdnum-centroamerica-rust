pub(crate) mod guatemala;
pub(crate) mod honduras;
pub(crate) mod nicaragua;

/// Municipios del departamento (desde 1), o 0 si el departamento no existe.
pub(crate) fn municipality_count(per_department: &[u8], department: u8) -> u8 {
    usize::from(department)
        .checked_sub(1)
        .and_then(|index| per_department.get(index))
        .copied()
        .unwrap_or(0)
}
