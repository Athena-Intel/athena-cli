pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// How hard to look: `quick`, `standard` or `thorough`. Deeper finds more and is surer, takes longer and costs more.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum StartGridRunInDepth {
    Quick,
    Standard,
    Thorough,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for StartGridRunInDepth {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Quick => serializer.serialize_str("quick"),
            Self::Standard => serializer.serialize_str("standard"),
            Self::Thorough => serializer.serialize_str("thorough"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for StartGridRunInDepth {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "quick" => Ok(Self::Quick),
            "standard" => Ok(Self::Standard),
            "thorough" => Ok(Self::Thorough),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for StartGridRunInDepth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Quick => write!(f, "quick"),
            Self::Standard => write!(f, "standard"),
            Self::Thorough => write!(f, "thorough"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
