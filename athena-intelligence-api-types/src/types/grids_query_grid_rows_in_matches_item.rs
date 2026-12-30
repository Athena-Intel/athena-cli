pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryGridRowsInMatchesItem {
    Matching,
    NotMatching,
    Unchecked,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QueryGridRowsInMatchesItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Matching => serializer.serialize_str("matching"),
            Self::NotMatching => serializer.serialize_str("not_matching"),
            Self::Unchecked => serializer.serialize_str("unchecked"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QueryGridRowsInMatchesItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "matching" => Ok(Self::Matching),
            "not_matching" => Ok(Self::NotMatching),
            "unchecked" => Ok(Self::Unchecked),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QueryGridRowsInMatchesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Matching => write!(f, "matching"),
            Self::NotMatching => write!(f, "not_matching"),
            Self::Unchecked => write!(f, "unchecked"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
