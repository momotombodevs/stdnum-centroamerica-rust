# stdnum-centroamerica

[![CI](https://github.com/momotombodevs/stdnum-centroamerica-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/momotombodevs/stdnum-centroamerica-rust/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/stdnum-centroamerica)](https://crates.io/crates/stdnum-centroamerica)
[![docs.rs](https://img.shields.io/docsrs/stdnum-centroamerica)](https://docs.rs/stdnum-centroamerica)

Validación, formato y lectura de documentos de identidad y fiscales de Centroamérica, y MRZ de ICAO 9303. Sin dependencias en el núcleo, sin `unsafe`. Equivale a [`momotombo/stdnum-centroamerica`](https://packagist.org/packages/momotombo/stdnum-centroamerica) v0.5.0 de PHP, más la corrección posterior de las fechas parciales en la MRZ: los tests comparan ambos con los mismos casos.

> Validate, format and parse Central American national and tax IDs (Guatemala, El Salvador, Honduras, Nicaragua, Costa Rica, Panama) and ICAO 9303 MRZ. Docs are in Spanish.

Comprueba la estructura del número. **No consulta registros oficiales**: un número válido puede no estar asignado a nadie.

## Instalación

```sh
cargo add stdnum-centroamerica
cargo add stdnum-centroamerica --features laravel   # regla para Laravel Rust
```

| Feature | Qué agrega | Rust |
|---------|------------|------|
| (ninguna) | validar, formatear y leer | 1.85 |
| `generate` | números sintéticos válidos para pruebas | 1.85 |
| `laravel` | regla de validación para Laravel Rust | 1.99 |

## Uso

Con un documento tipado:

```rust
use stdnum_centroamerica::{Document, Parse, ValidationError, gt, ni};

assert!(gt::Nit.is_valid("576937-K"));
assert_eq!(gt::Nit.validate("576937-1"), Err(ValidationError::Checksum));

let cedula = ni::Cedula { strict_letter: true, ..Default::default() };
assert_eq!(cedula.format("0012510750012S"), "001-251075-0012S");
assert_eq!(cedula.validate("001-251075-0012A"), Err(ValidationError::Checksum));

let datos = cedula.parse("001-251075-0012S").unwrap();
assert_eq!((datos.birth_day, datos.birth_month), (25, 10));
// El número no dice el siglo: se ofrecen los años posibles a una fecha dada.
assert_eq!(datos.birth_year_candidates(Some((2026, 12, 2))), [1975]);
```

Por clave, cuando el documento se conoce en tiempo de ejecución:

```rust
use stdnum_centroamerica::{self as stdnum, DocumentError, Options, ValidationError};

fn main() -> Result<(), DocumentError> {
    assert!(stdnum::is_valid("sv.dui", "12345678-4")?);
    assert_eq!(stdnum::format("sv.dui", "123456784")?, "12345678-4");

    let options = Options::new().strict_letter(true);
    let result = stdnum::validate_with("ni.cedula", "001-010190-0001A", options)?;
    assert_eq!(result, Err(ValidationError::Checksum));
    Ok(())
}
```

Las claves no distinguen mayúsculas. `keys()` y `describe()` listan los documentos; `by_key()` y `by_key_with()` devuelven un `AnyDocument` para reutilizarlo.

| `ValidationError` | Significado |
|-------------------|-------------|
| `Format` | longitud, caracteres o estructura incorrectos |
| `Component` | un componente (fecha, departamento, municipio, prefijo) fuera de lo permitido |
| `Checksum` | el dígito o la letra de control no coincide |

## Documentos soportados

**completa** = valida formato y dígito verificador; **formato** = valida longitud, caracteres y rangos básicos.

| País | Documento | Clave | Nivel |
|------|-----------|-------|-------|
| Guatemala | NIT | `gt.nit` | completa |
| Guatemala | DPI (CUI) | `gt.dpi` | completa (verificador, departamento y municipio) |
| El Salvador | DUI | `sv.dui` | completa |
| El Salvador | NIT | `sv.nit` | completa (acepta también el DUI de 9 dígitos) |
| El Salvador | NRC | `sv.nrc` | formato |
| Honduras | Número de identidad | `hn.identidad` | formato (departamento y municipio válidos) |
| Honduras | RTN | `hn.rtn` | formato |
| Nicaragua | Cédula | `ni.cedula` | formato (fecha y municipio; letra solo con `strict_letter`) |
| Nicaragua | RUC | `ni.ruc` | formato |
| Costa Rica | Cédula física | `cr.cedula_fisica` | formato |
| Costa Rica | Cédula jurídica | `cr.cedula_juridica` | formato |
| Costa Rica | DIMEX | `cr.dimex` | formato |
| Costa Rica | NITE | `cr.nite` | formato |
| Panamá | Cédula | `pa.cedula` | formato |
| Panamá | RUC | `pa.ruc` | formato (no valida el DV) |
| Internacional | MRZ de pasaporte (TD3) | `mrz.td3` | completa (ICAO 9303) |
| Internacional | MRZ de cédula (TD1) | `mrz.td1` | completa (ICAO 9303) |
| Internacional | MRZ de identidad (TD2) | `mrz.td2` | completa (ICAO 9303) |

`parse` está disponible en `gt.dpi`, `hn.identidad`, `ni.cedula`, `pa.cedula` y las tres MRZ. Lo que devuelve son datos personales: trátelo como tal. `{:?}` omite los que identifican a la persona, para que no acaben en registros.

### Opciones

| Documento | Opción | Por defecto | Efecto |
|-----------|--------|-------------|--------|
| `ni::Cedula` | `strict_letter` | `false` | comprueba la letra de control (módulo 23, no oficial) |
| `ni::Cedula` | `strict_municipality` | `false` | exige un código de la lista conocida, que está incompleta |
| `gt::Dpi` | `strict_municipality` | `true` | exige un municipio que exista en el departamento |
| `ni::Ruc` | `cedula` | `Cedula::default()` | la cédula con la que se validan los RUC de personas |
| `sv::Nit` | `dui` | `Dui` | el DUI con el que se validan los NIT de 9 dígitos |

### Advertencias

- **Entrada**: se aceptan espacios y guiones, también los Unicode que llegan al copiar de un PDF o de Word. Puntos, barras y guiones bajos se rechazan.
- `format` y `compact` no validan: con un número inválido devuelven el texto limpio, sin garantía de forma.
- En **Nicaragua**, el CSE no publica la fórmula de la letra; por eso no se comprueba por defecto.
- En **Guatemala**, `CF` (consumidor final) no es un NIT y se rechaza; acéptelo aparte si su formulario lo admite.
- En **Panamá** los guiones forman parte del número: guarde `format`, no `compact`.
- En **Honduras**, el año de inscripción se compara con la fecha UTC del sistema.
- En **WebAssembly** sin sistema operativo (`wasm32-unknown-unknown`) la biblioteca estándar no tiene reloj y leerlo causa un `panic!`: afecta a `hn.identidad` y a `birth_year_candidates(None)` de Nicaragua, al que puede pasarle la fecha.
- Para un documento propio, implemente el trait `Document`; no hay un registro global como `Registry::register()` de PHP.

Las fuentes de cada regla están en [docs/fuentes.md](https://github.com/momotombodevs/stdnum-centroamerica-rust/blob/main/docs/fuentes.md).

## Números de prueba

Con el feature `generate`. Son aleatorios: pueden coincidir por azar con uno real, así que no los use como datos de personas.

```rust
use stdnum_centroamerica::{Document, Generate, gt};

let dpi = gt::Dpi::default();
assert!(dpi.is_valid(&dpi.generate()));
```

## Laravel Rust

Con el feature `laravel`. No hay nada que registrar: la regla se usa en `#[validate(...)]`.

```rust
use stdnum_centroamerica::laravel::StdNum;
use stdnum_centroamerica::{ValidationError, ni};

#[laravel::input]
#[validate(anyone)]
pub struct Registro {
    #[validate(required, StdNum::new("ni.cedula"), label = "cédula")]
    cedula: String,

    #[validate(StdNum::document(ni::Cedula { strict_letter: true, ..Default::default() }))]
    cedula_estricta: Option<String>,

    #[validate(required, StdNum::new("ni.ruc").message_for(ValidationError::Component, "RUC no válido."))]
    ruc: String,
}
```

En código: `rules.field("nit", [Rule::custom(StdNum::new("gt.nit"))])`. Para guardar el número normalizado, use `compact` (o `format` en Panamá) en el handler, después de `Valid<T>`.

| Error | Mensaje por defecto |
|-------|---------------------|
| `Format` | El campo :attribute no tiene el formato de :document. |
| `Component` | El campo :attribute tiene datos que no son válidos para :document. |
| `Checksum` | El dígito de control de :attribute no coincide. |

`message_for` reemplaza el mensaje de un motivo; `.message(...)`, de Laravel Rust, el de todos.

Laravel Rust está en beta y cambia su API entre versiones menores. Su aplicación debe usar la que corresponda:

| `stdnum-centroamerica` | Laravel Rust |
|------------------------|--------------|
| 0.2 | 0.5 |
| 0.1 | 0.1.4 |

## Proyectos de ejemplo

Ambos usan el crate de esta carpeta (`path = "../.."`).

- [`examples/rust-app`](https://github.com/momotombodevs/stdnum-centroamerica-rust/tree/main/examples/rust-app), creado con `cargo new`. `cargo run` genera y valida un número de cada documento; `cargo run -- ni.cedula 001-251075-0012S` valida el que usted indique.
- [`examples/laravel-app`](https://github.com/momotombodevs/stdnum-centroamerica-rust/tree/main/examples/laravel-app), creado con `laravel new --rust`. El formulario está en `/registrations/create`.

```sh
cd examples/laravel-app
cp .env.example .env      # usa SQLite
npm install
laravel key:generate
laravel migrate
laravel dev               # http://127.0.0.1:8000/registrations/create
```

## Desarrollo

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

`tests/fixtures/` sale del paquete PHP, que es la fuente de verdad: `php tools/export-fixtures.php <carpeta>`. Si PHP cambia una regla, se exportan de nuevo y se corrige Rust.

## Otras versiones

[PHP](https://github.com/momotombodevs/stdnum-centroamerica) · [JavaScript](https://github.com/momotombodevs/stdnum-centroamerica-js) · [Python](https://github.com/momotombodevs/stdnum-centroamerica-py)

## Licencia

MIT
