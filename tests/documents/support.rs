use std::path::Path;

use serde::Deserialize;
use stdnum_centroamerica::{AnyDocument, Options, by_key_with, keys, ni};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fixture {
    pub reference_date: String,
    pub cases: Vec<Case>,
}

#[derive(Deserialize)]
pub struct Case {
    options: CaseOptions,
    pub input: String,
    pub valid: bool,
    pub error: Option<String>,
    pub compact: String,
    pub format: Option<String>,
    pub parse: serde_json::Value,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CaseOptions {
    strict_municipality: Option<bool>,
    strict_letter: Option<bool>,
    cedula: Option<Box<CaseOptions>>,
}

impl CaseOptions {
    fn to_options(&self) -> Options {
        let mut options = Options::new();
        if let Some(strict) = self.strict_municipality {
            options = options.strict_municipality(strict);
        }
        if let Some(strict) = self.strict_letter {
            options = options.strict_letter(strict);
        }
        if let Some(cedula) = &self.cedula {
            options = options.cedula(ni::Cedula {
                strict_municipality: cedula.strict_municipality.unwrap_or_default(),
                strict_letter: cedula.strict_letter.unwrap_or_default(),
            });
        }
        options
    }
}

impl Case {
    pub fn document(&self, key: &str) -> AnyDocument {
        by_key_with(key, self.options.to_options()).unwrap()
    }
}

pub fn fixtures() -> impl Iterator<Item = (&'static str, Fixture)> {
    keys().iter().map(|key| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fixtures/{key}.json"));
        let json = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{key}: {e}"));
        let fixture: Fixture = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{key}: {e}"));
        assert!(fixture.cases.iter().any(|case| case.valid), "{key}");
        assert!(fixture.cases.iter().any(|case| !case.valid), "{key}");
        (*key, fixture)
    })
}
