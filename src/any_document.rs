use crate::{
    Document, DocumentError, DocumentInfo, Level, Options, Parse, ValidationError, cr, gt, hn, mrz,
    ni, pa, sv,
};

macro_rules! documents {
    ($($variant:ident($type:ty): $key:literal, $country:literal, $name:literal, $level:ident;)+) => {
        /// Cualquiera de los documentos incluidos, para elegirlo en tiempo de ejecución.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        #[non_exhaustive]
        pub enum AnyDocument {
            $(
                #[doc = concat!("`", $key, "`")]
                $variant($type),
            )+
        }

        $(
            impl From<$type> for AnyDocument {
                fn from(document: $type) -> Self {
                    Self::$variant(document)
                }
            }
        )+

        pub(crate) const KEYS: &[&str] = &[$($key),+];

        pub(crate) const CATALOG: &[DocumentInfo] = &[
            $(DocumentInfo { key: $key, country: $country, name: $name, level: Level::$level }),+
        ];

        impl AnyDocument {
            pub(crate) fn from_key(key: &str) -> Option<Self> {
                $(
                    if key.eq_ignore_ascii_case($key) {
                        return Some(Self::$variant(<$type>::default()));
                    }
                )+
                None
            }

            /// Clave, país, nombre y alcance de la validación.
            #[must_use]
            pub fn info(&self) -> &'static DocumentInfo {
                match self {
                    $(Self::$variant(_) => &DocumentInfo {
                        key: $key,
                        country: $country,
                        name: $name,
                        level: Level::$level,
                    },)+
                }
            }

            fn as_document(&self) -> &dyn Document {
                match self {
                    $(Self::$variant(document) => document,)+
                }
            }
        }

        #[cfg(feature = "generate")]
        impl crate::Generate for AnyDocument {
            fn generate(&self) -> String {
                match self {
                    $(Self::$variant(document) => document.generate(),)+
                }
            }
        }
    };
}

documents! {
    GtNit(gt::Nit): "gt.nit", "GT", "NIT", Complete;
    GtDpi(gt::Dpi): "gt.dpi", "GT", "DPI (CUI)", Complete;
    SvDui(sv::Dui): "sv.dui", "SV", "DUI", Complete;
    SvNit(sv::Nit): "sv.nit", "SV", "NIT", Complete;
    SvNrc(sv::Nrc): "sv.nrc", "SV", "NRC", Format;
    HnIdentidad(hn::Identidad): "hn.identidad", "HN", "Número de identidad", Format;
    HnRtn(hn::Rtn): "hn.rtn", "HN", "RTN", Format;
    NiCedula(ni::Cedula): "ni.cedula", "NI", "Cédula", Format;
    NiRuc(ni::Ruc): "ni.ruc", "NI", "RUC", Format;
    CrCedulaFisica(cr::CedulaFisica): "cr.cedula_fisica", "CR", "Cédula física", Format;
    CrCedulaJuridica(cr::CedulaJuridica): "cr.cedula_juridica", "CR", "Cédula jurídica", Format;
    CrDimex(cr::Dimex): "cr.dimex", "CR", "DIMEX", Format;
    CrNite(cr::Nite): "cr.nite", "CR", "NITE", Format;
    PaCedula(pa::Cedula): "pa.cedula", "PA", "Cédula", Format;
    PaRuc(pa::Ruc): "pa.ruc", "PA", "RUC", Format;
    MrzTd3(mrz::Td3): "mrz.td3", "ICAO", "MRZ de pasaporte (TD3)", Complete;
    MrzTd1(mrz::Td1): "mrz.td1", "ICAO", "MRZ de cédula (TD1)", Complete;
    MrzTd2(mrz::Td2): "mrz.td2", "ICAO", "MRZ de identidad (TD2)", Complete;
}

/// Componentes leídos por clave.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Parsed {
    /// `gt.dpi`
    GtDpi(gt::DpiData),
    /// `hn.identidad`
    HnIdentidad(hn::IdentidadData),
    /// `ni.cedula`
    NiCedula(ni::CedulaData),
    /// `pa.cedula`
    PaCedula(pa::CedulaData),
    /// `mrz.td1`, `mrz.td2` y `mrz.td3`
    Mrz(mrz::MrzData),
}

impl AnyDocument {
    /// Componentes de un número válido, o `None` si no lo es.
    ///
    /// # Errors
    ///
    /// [`DocumentError::NotParseable`] si el número de este documento no codifica datos.
    pub fn parse(&self, number: &str) -> Result<Option<Parsed>, DocumentError> {
        Ok(match self {
            Self::GtDpi(document) => document.parse(number).map(Parsed::GtDpi),
            Self::HnIdentidad(document) => document.parse(number).map(Parsed::HnIdentidad),
            Self::NiCedula(document) => document.parse(number).map(Parsed::NiCedula),
            Self::PaCedula(document) => document.parse(number).map(Parsed::PaCedula),
            Self::MrzTd1(document) => document.parse(number).map(Parsed::Mrz),
            Self::MrzTd2(document) => document.parse(number).map(Parsed::Mrz),
            Self::MrzTd3(document) => document.parse(number).map(Parsed::Mrz),
            _ => return Err(DocumentError::NotParseable(self.info().key)),
        })
    }

    pub(crate) fn with_options(mut self, options: Options) -> Result<Self, DocumentError> {
        let accepted: &'static [&'static str] = match &mut self {
            Self::GtDpi(dpi) => {
                set(&mut dpi.strict_municipality, options.strict_municipality);
                &["strictMunicipality"]
            }
            Self::NiCedula(cedula) => {
                set(&mut cedula.strict_municipality, options.strict_municipality);
                set(&mut cedula.strict_letter, options.strict_letter);
                &["strictMunicipality", "strictLetter"]
            }
            Self::NiRuc(ruc) => {
                set(&mut ruc.cedula, options.cedula);
                &["cedula"]
            }
            Self::SvNit(nit) => {
                set(&mut nit.dui, options.dui);
                &["dui"]
            }
            _ => &[],
        };

        let unsupported: Vec<_> = options
            .names()
            .filter(|name| !accepted.contains(name))
            .collect();
        if unsupported.is_empty() {
            Ok(self)
        } else {
            Err(DocumentError::UnsupportedOptions {
                key: self.info().key,
                unsupported,
                accepted,
            })
        }
    }
}

fn set<T>(field: &mut T, option: Option<T>) {
    if let Some(value) = option {
        *field = value;
    }
}

impl Document for AnyDocument {
    fn validate(&self, number: &str) -> Result<(), ValidationError> {
        self.as_document().validate(number)
    }

    fn compact(&self, number: &str) -> String {
        self.as_document().compact(number)
    }

    fn format(&self, number: &str) -> String {
        self.as_document().format(number)
    }
}
