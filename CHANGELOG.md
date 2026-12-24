# Changelog

Formato de [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/); versiones según [SemVer](https://semver.org/lang/es/).

## [Unreleased]

## [0.2.0] - 2026-12-24

> Cambio incompatible: el feature `laravel` pide Laravel Rust 0.5, y varios tipos son `#[non_exhaustive]`.

### Cambiado
- Feature `laravel`: usa `laravel-rust` 0.5 (cualquier 0.5.x) en lugar de la 0.1.4 exacta. Para seguir en la 0.1.4, use la 0.1 de este crate.
- `ValidationError`, `Level`, `pa::CedulaKind` y los datos que devuelve `parse` (`gt::DpiData`, `hn::IdentidadData`, `ni::CedulaData`, `pa::CedulaData`, `mrz::MrzData`) son `#[non_exhaustive]`, para poder crecer sin romper su código: un `match` necesita un brazo `_`, y los datos se leen igual pero no se construyen con un literal.
- `{:?}` de los datos que devuelve `parse` omite los que identifican a la persona (nombres, números, fechas, sexo y la nacionalidad de la MRZ), para que no acaben en registros. Sigue mostrando el emisor, el tipo de documento y los códigos de lugar, que pueden indicar que alguien nació en el extranjero o está naturalizado. Los campos se leen igual.
- Documentado: `hn.identidad` y `ni::CedulaData::birth_year_candidates(None)` leen el reloj del sistema, que no existe en `wasm32-unknown-unknown`.

### Corregido
- `mrz::Td1`, `mrz::Td2` y `mrz::Td3` aceptan una fecha de nacimiento conocida solo en parte, con `<<` en el año, el mes o el día que falta (`7408<<`), como dice ICAO Doc 9303-3, 4.8; antes solo admitían la fecha completa o toda desconocida. `parse` la devuelve tal como aparece, así que `birth_date` puede traer `<<`: compruébelo antes de convertirla en una fecha.

## [0.1.0] - 2026-12-02

### Agregado
- Los 18 documentos de `momotombo/stdnum-centroamerica` (PHP) v0.5.0, con sus opciones, `validate`, `format`, `compact` y `parse`.
- API por clave: `by_key`, `is_valid`, `validate`, `format`, `compact`, `parse`, `keys` y `describe`.
- Feature `generate`: números sintéticos válidos.
- Feature `laravel`: regla `StdNum` para `laravel-rust` 0.1.4.
