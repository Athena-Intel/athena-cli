pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The PDF's paper, upright, with one-inch margins. Only read together with `output_type=pdf`.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DownloadAssetsRequestPaperSize {
    Letter,
    Legal,
    Tabloid,
    A4,
    A3,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for DownloadAssetsRequestPaperSize {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Letter => serializer.serialize_str("letter"),
            Self::Legal => serializer.serialize_str("legal"),
            Self::Tabloid => serializer.serialize_str("tabloid"),
            Self::A4 => serializer.serialize_str("a4"),
            Self::A3 => serializer.serialize_str("a3"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for DownloadAssetsRequestPaperSize {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "letter" => Ok(Self::Letter),
            "legal" => Ok(Self::Legal),
            "tabloid" => Ok(Self::Tabloid),
            "a4" => Ok(Self::A4),
            "a3" => Ok(Self::A3),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for DownloadAssetsRequestPaperSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Letter => write!(f, "letter"),
            Self::Legal => write!(f, "legal"),
            Self::Tabloid => write!(f, "tabloid"),
            Self::A4 => write!(f, "a4"),
            Self::A3 => write!(f, "a3"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
