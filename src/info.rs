/// Alcance de la validación de un documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Level {
    /// Valida formato y dígito o letra de control.
    Complete,
    /// Valida longitud, caracteres y rangos básicos, sin dígito de control.
    Format,
}

/// Documento incluido en el crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentInfo {
    /// Clave `país.documento`, p. ej. `gt.nit`.
    pub key: &'static str,
    /// Código ISO 3166-1 alfa-2, o `ICAO` para estándares internacionales.
    pub country: &'static str,
    /// Nombre del documento, p. ej. `NIT`.
    pub name: &'static str,
    /// Alcance de la validación.
    pub level: Level,
}
