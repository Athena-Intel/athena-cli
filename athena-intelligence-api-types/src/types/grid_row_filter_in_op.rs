pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// How to compare. A criterion is compared by verdict.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GridRowFilterInOp {
    Is,
    IsNot,
    Contains,
    AtLeast,
    AtMost,
    Empty,
    NotEmpty,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GridRowFilterInOp {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Is => serializer.serialize_str("is"),
            Self::IsNot => serializer.serialize_str("is_not"),
            Self::Contains => serializer.serialize_str("contains"),
            Self::AtLeast => serializer.serialize_str("at_least"),
            Self::AtMost => serializer.serialize_str("at_most"),
            Self::Empty => serializer.serialize_str("empty"),
            Self::NotEmpty => serializer.serialize_str("not_empty"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GridRowFilterInOp {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "is" => Ok(Self::Is),
            "is_not" => Ok(Self::IsNot),
            "contains" => Ok(Self::Contains),
            "at_least" => Ok(Self::AtLeast),
            "at_most" => Ok(Self::AtMost),
            "empty" => Ok(Self::Empty),
            "not_empty" => Ok(Self::NotEmpty),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GridRowFilterInOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Is => write!(f, "is"),
            Self::IsNot => write!(f, "is_not"),
            Self::Contains => write!(f, "contains"),
            Self::AtLeast => write!(f, "at_least"),
            Self::AtMost => write!(f, "at_most"),
            Self::Empty => write!(f, "empty"),
            Self::NotEmpty => write!(f, "not_empty"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
