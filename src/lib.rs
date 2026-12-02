//! Validación de documentos de identidad y fiscales de Centroamérica, y MRZ de ICAO 9303.
//!
//! Comprueba la estructura del número; no consulta registros oficiales: un número válido puede
//! no estar asignado a nadie.
//!
//! Con un documento tipado:
//!
//! ```
//! use stdnum_centroamerica::{Document, Parse, ValidationError, gt, ni};
//!
//! assert!(gt::Nit.is_valid("576937-K"));
//! assert_eq!(gt::Nit.validate("576937-1"), Err(ValidationError::Checksum));
//!
//! let cedula = ni::Cedula { strict_letter: true, ..Default::default() };
//! assert_eq!(cedula.format("0012510750012S"), "001-251075-0012S");
//! assert_eq!(cedula.parse("001-251075-0012S").unwrap().birth_month, 10);
//! ```
//!
//! O por clave, cuando el documento se conoce en tiempo de ejecución:
//!
//! ```
//! use stdnum_centroamerica as stdnum;
//!
//! assert!(stdnum::is_valid("sv.dui", "12345678-4")?);
//! assert_eq!(stdnum::format("sv.dui", "123456784")?, "12345678-4");
//! # Ok::<(), stdnum::DocumentError>(())
//! ```
//!
//! # Features
//!
//! - `generate`: números sintéticos válidos para pruebas (`Generate`).
//! - `laravel`: regla de validación para Laravel Rust (`laravel::StdNum`). Pide Rust 1.99.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]

mod any_document;
mod data;
mod document;
mod error;
mod info;
mod normalize;
mod options;
#[cfg(feature = "generate")]
mod random;
mod util;

pub mod cr;
pub mod gt;
pub mod hn;
#[cfg(feature = "laravel")]
pub mod laravel;
pub mod mrz;
pub mod ni;
pub mod pa;
pub mod sv;

pub use any_document::{AnyDocument, Parsed};
#[cfg(feature = "generate")]
pub use document::Generate;
pub use document::{Document, Parse};
pub use error::{DocumentError, ValidationError};
pub use info::{DocumentInfo, Level};
pub use options::Options;

/// Claves de los documentos incluidos.
#[must_use]
pub fn keys() -> &'static [&'static str] {
    any_document::KEYS
}

/// Clave, país, nombre y alcance de la validación de cada documento incluido.
#[must_use]
pub fn describe() -> &'static [DocumentInfo] {
    any_document::CATALOG
}

/// Documento de una clave, sin distinguir mayúsculas, con sus opciones por defecto.
///
/// # Errors
///
/// [`DocumentError::UnknownDocument`] si la clave no existe.
pub fn by_key(key: &str) -> Result<AnyDocument, DocumentError> {
    AnyDocument::from_key(key)
        .ok_or_else(|| DocumentError::UnknownDocument(key.to_ascii_lowercase()))
}

/// Como [`by_key`], con opciones.
///
/// # Errors
///
/// Los de [`by_key`], y [`DocumentError::UnsupportedOptions`] si el documento no acepta alguna.
pub fn by_key_with(key: &str, options: Options) -> Result<AnyDocument, DocumentError> {
    by_key(key)?.with_options(options)
}

/// Indica si el número es válido. Ver [`Document::is_valid`].
///
/// # Errors
///
/// Los de [`by_key`].
pub fn is_valid(key: &str, number: &str) -> Result<bool, DocumentError> {
    Ok(by_key(key)?.is_valid(number))
}

/// Valida el número: el resultado exterior es el de la clave y el interior, el del número.
///
/// # Errors
///
/// Los de [`by_key`].
pub fn validate(key: &str, number: &str) -> Result<Result<(), ValidationError>, DocumentError> {
    Ok(by_key(key)?.validate(number))
}

/// Como [`validate`], con opciones.
///
/// # Errors
///
/// Los de [`by_key_with`].
pub fn validate_with(
    key: &str,
    number: &str,
    options: Options,
) -> Result<Result<(), ValidationError>, DocumentError> {
    Ok(by_key_with(key, options)?.validate(number))
}

/// Forma legible del número. Ver [`Document::format`].
///
/// # Errors
///
/// Los de [`by_key`].
pub fn format(key: &str, number: &str) -> Result<String, DocumentError> {
    Ok(by_key(key)?.format(number))
}

/// Forma compacta del número. Ver [`Document::compact`].
///
/// # Errors
///
/// Los de [`by_key`].
pub fn compact(key: &str, number: &str) -> Result<String, DocumentError> {
    Ok(by_key(key)?.compact(number))
}

/// Componentes de un número válido, o `None` si no lo es.
///
/// # Errors
///
/// Los de [`by_key`] y [`AnyDocument::parse`].
pub fn parse(key: &str, number: &str) -> Result<Option<Parsed>, DocumentError> {
    by_key(key)?.parse(number)
}

/// Número sintético válido. Ver [`Generate::generate`].
///
/// # Errors
///
/// Los de [`by_key`].
#[cfg(feature = "generate")]
pub fn generate(key: &str) -> Result<String, DocumentError> {
    Ok(by_key(key)?.generate())
}

#[cfg(all(doctest, feature = "generate", feature = "laravel"))]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
