pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GridAnswerDetailOutFoundVerdict {
    Met,
    Partly,
    NotMet,
    CouldNotTell,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GridAnswerDetailOutFoundVerdict {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Met => serializer.serialize_str("met"),
            Self::Partly => serializer.serialize_str("partly"),
            Self::NotMet => serializer.serialize_str("not_met"),
            Self::CouldNotTell => serializer.serialize_str("could_not_tell"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GridAnswerDetailOutFoundVerdict {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "met" => Ok(Self::Met),
            "partly" => Ok(Self::Partly),
            "not_met" => Ok(Self::NotMet),
            "could_not_tell" => Ok(Self::CouldNotTell),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GridAnswerDetailOutFoundVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Met => write!(f, "met"),
            Self::Partly => write!(f, "partly"),
            Self::NotMet => write!(f, "not_met"),
            Self::CouldNotTell => write!(f, "could_not_tell"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
