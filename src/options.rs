use crate::{ni, sv};

/// Opciones para elegir un documento por clave; las que no se fijan conservan su valor por
/// defecto. Con un documento tipado, use directamente los campos de su struct.
///
/// ```
/// use stdnum_centroamerica::{self as stdnum, Options, ValidationError};
///
/// let options = Options::new().strict_letter(true);
/// let result = stdnum::validate_with("ni.cedula", "001-010190-0001A", options)?;
///
/// assert_eq!(result, Err(ValidationError::Checksum));
/// # Ok::<(), stdnum::DocumentError>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Options {
    pub(crate) strict_municipality: Option<bool>,
    pub(crate) strict_letter: Option<bool>,
    pub(crate) cedula: Option<ni::Cedula>,
    pub(crate) dui: Option<sv::Dui>,
}

impl Options {
    /// Sin opciones: el documento usa sus valores por defecto.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// `gt.dpi` y `ni.cedula`: exige un municipio de la lista conocida.
    #[must_use]
    pub fn strict_municipality(mut self, strict: bool) -> Self {
        self.strict_municipality = Some(strict);
        self
    }

    /// `ni.cedula`: comprueba la letra de control.
    #[must_use]
    pub fn strict_letter(mut self, strict: bool) -> Self {
        self.strict_letter = Some(strict);
        self
    }

    /// `ni.ruc`: cédula con la que se validan los RUC de personas con cédula.
    #[must_use]
    pub fn cedula(mut self, cedula: ni::Cedula) -> Self {
        self.cedula = Some(cedula);
        self
    }

    /// `sv.nit`: DUI con el que se validan los NIT de 9 dígitos.
    #[must_use]
    pub fn dui(mut self, dui: sv::Dui) -> Self {
        self.dui = Some(dui);
        self
    }

    /// Nombres de las opciones fijadas, como en PHP.
    pub(crate) fn names(&self) -> impl Iterator<Item = &'static str> {
        [
            self.strict_municipality.map(|_| "strictMunicipality"),
            self.strict_letter.map(|_| "strictLetter"),
            self.cedula.map(|_| "cedula"),
            self.dui.map(|_| "dui"),
        ]
        .into_iter()
        .flatten()
    }
}
