pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The file to write
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SemanticModelExportRequestInFormat {
    Csv,
    Xlsx,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SemanticModelExportRequestInFormat {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Csv => serializer.serialize_str("csv"),
            Self::Xlsx => serializer.serialize_str("xlsx"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SemanticModelExportRequestInFormat {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "csv" => Ok(Self::Csv),
            "xlsx" => Ok(Self::Xlsx),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SemanticModelExportRequestInFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Csv => write!(f, "csv"),
            Self::Xlsx => write!(f, "xlsx"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
