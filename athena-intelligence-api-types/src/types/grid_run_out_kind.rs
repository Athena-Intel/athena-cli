pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// `find`: it looks for rows. `fill`: it answers for rows.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GridRunOutKind {
    Find,
    Fill,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GridRunOutKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Find => serializer.serialize_str("find"),
            Self::Fill => serializer.serialize_str("fill"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GridRunOutKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "find" => Ok(Self::Find),
            "fill" => Ok(Self::Fill),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GridRunOutKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Find => write!(f, "find"),
            Self::Fill => write!(f, "fill"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
