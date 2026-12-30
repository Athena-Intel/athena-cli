pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// claimed or nothing_ready.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ClaimNextTaskOutResult {
    Claimed,
    NothingReady,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ClaimNextTaskOutResult {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Claimed => serializer.serialize_str("claimed"),
            Self::NothingReady => serializer.serialize_str("nothing_ready"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ClaimNextTaskOutResult {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "claimed" => Ok(Self::Claimed),
            "nothing_ready" => Ok(Self::NothingReady),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ClaimNextTaskOutResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Claimed => write!(f, "claimed"),
            Self::NothingReady => write!(f, "nothing_ready"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
