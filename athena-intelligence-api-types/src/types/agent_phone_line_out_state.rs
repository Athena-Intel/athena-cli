pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// current: the line answers on the model a publish would write. publish_changes_model: it answers on model, as written when the agent was last published or its number attached, and publishing the agent again moves it to model_after_publish. not_routed: no routing rule of this deployment answers the number for this agent (voice is off in the published configuration, or the agent was not published since the number was attached). unknown: the line's routing could not be read just now
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AgentPhoneLineOutState {
    Current,
    PublishChangesModel,
    NotRouted,
    Unknown,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AgentPhoneLineOutState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Current => serializer.serialize_str("current"),
            Self::PublishChangesModel => serializer.serialize_str("publish_changes_model"),
            Self::NotRouted => serializer.serialize_str("not_routed"),
            Self::Unknown => serializer.serialize_str("unknown"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AgentPhoneLineOutState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "current" => Ok(Self::Current),
            "publish_changes_model" => Ok(Self::PublishChangesModel),
            "not_routed" => Ok(Self::NotRouted),
            "unknown" => Ok(Self::Unknown),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AgentPhoneLineOutState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Current => write!(f, "current"),
            Self::PublishChangesModel => write!(f, "publish_changes_model"),
            Self::NotRouted => write!(f, "not_routed"),
            Self::Unknown => write!(f, "unknown"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
