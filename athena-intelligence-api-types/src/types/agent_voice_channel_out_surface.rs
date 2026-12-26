pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// chat_voice for voice in chat; calls for every call channel
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AgentVoiceChannelOutSurface {
    ChatVoice,
    Calls,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for AgentVoiceChannelOutSurface {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::ChatVoice => serializer.serialize_str("chat_voice"),
            Self::Calls => serializer.serialize_str("calls"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for AgentVoiceChannelOutSurface {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "chat_voice" => Ok(Self::ChatVoice),
            "calls" => Ok(Self::Calls),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for AgentVoiceChannelOutSurface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ChatVoice => write!(f, "chat_voice"),
            Self::Calls => write!(f, "calls"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
