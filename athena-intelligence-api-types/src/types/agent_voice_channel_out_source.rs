pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Where the model comes from: agent when it is the one stored on this agent's channel, deployment when it is the deployment's own
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AgentVoiceChannelOutSource {
    Agent,
    Deployment,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AgentVoiceChannelOutSource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Agent => serializer.serialize_str("agent"),
            Self::Deployment => serializer.serialize_str("deployment"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AgentVoiceChannelOutSource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "agent" => Ok(Self::Agent),
            "deployment" => Ok(Self::Deployment),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AgentVoiceChannelOutSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Agent => write!(f, "agent"),
            Self::Deployment => write!(f, "deployment"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
