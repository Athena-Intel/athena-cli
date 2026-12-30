pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// created: every task of the plan exists. partly_created: the plan stopped part way, and nothing it created was undone.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TaskPlanOutResult {
    Created,
    PartlyCreated,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for TaskPlanOutResult {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Created => serializer.serialize_str("created"),
            Self::PartlyCreated => serializer.serialize_str("partly_created"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for TaskPlanOutResult {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "created" => Ok(Self::Created),
            "partly_created" => Ok(Self::PartlyCreated),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for TaskPlanOutResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Created => write!(f, "created"),
            Self::PartlyCreated => write!(f, "partly_created"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
