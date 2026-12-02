use stdnum_centroamerica::{self as stdnum, Document, DocumentError, Parse, gt, ni};

fn main() -> Result<(), DocumentError> {
    println!("NIT: {:?}", gt::Nit.validate("576937-1"));

    let cedula = ni::Cedula {
        strict_letter: true,
        ..Default::default()
    };
    if let Some(data) = cedula.parse("001-251075-0012S") {
        println!("Años posibles: {:?}", data.birth_year_candidates(None));
    }

    for info in stdnum::describe() {
        println!("{:<20} {}", info.key, info.name);
    }
    println!("DUI: {}", stdnum::format("sv.dui", "123456784")?);
    Ok(())
}
