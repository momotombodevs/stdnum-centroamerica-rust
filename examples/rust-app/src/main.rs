use std::error::Error;

use stdnum_centroamerica::{self as stdnum, Document, Generate};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => list_documents(),
        [key, number] => check(key, number),
        _ => Err("Uso: cargo run [-- <clave> <número>]".into()),
    }
}

fn list_documents() -> Result<(), Box<dyn Error>> {
    for key in stdnum::keys() {
        let document = stdnum::by_key(key)?;
        let number = document.generate();
        document.validate(&number)?;
        println!(
            "{key:<20} {}",
            document.format(&number).replace('\n', " / ")
        );
    }
    Ok(())
}

fn check(key: &str, number: &str) -> Result<(), Box<dyn Error>> {
    let document = stdnum::by_key(key)?;
    document.validate(number)?;

    println!("válido:   {}", document.format(number));
    println!("compacto: {}", document.compact(number));
    if let Ok(Some(parsed)) = document.parse(number) {
        println!("datos:    {parsed:#?}");
    }
    Ok(())
}
