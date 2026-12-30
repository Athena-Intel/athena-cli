pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Whether its branch merges without conflicts; it says nothing of reviews or checks. unknown while GitHub works it out, which being asked starts: read again in a few seconds. A closed one stays unknown.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PullRequestDetailsOutMergeable {
    Mergeable,
    Conflicting,
    Unknown,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PullRequestDetailsOutMergeable {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Mergeable => serializer.serialize_str("mergeable"),
            Self::Conflicting => serializer.serialize_str("conflicting"),
            Self::Unknown => serializer.serialize_str("unknown"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PullRequestDetailsOutMergeable {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "mergeable" => Ok(Self::Mergeable),
            "conflicting" => Ok(Self::Conflicting),
            "unknown" => Ok(Self::Unknown),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PullRequestDetailsOutMergeable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mergeable => write!(f, "mergeable"),
            Self::Conflicting => write!(f, "conflicting"),
            Self::Unknown => write!(f, "unknown"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
