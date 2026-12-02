//! Documentos de Panamá.
//!
//! Tomo y asiento tienen longitud variable, así que los guiones forman parte del número: la
//! forma canónica es [`format`](crate::Document::format); [`compact`](crate::Document::compact)
//! los quita y pierde esa información.

mod cedula;
mod ruc;

pub use cedula::{Cedula, CedulaData, CedulaKind};
pub use ruc::Ruc;
