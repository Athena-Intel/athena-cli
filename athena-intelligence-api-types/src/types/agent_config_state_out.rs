pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One state of a collab agent's configuration: its draft, or its publication.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AgentConfigStateOut {
    /// Channel settings by channel or mode ID: the fields the channel overrides, by their camelCase keys, plus systemPrompt when it has a prompt of its own. A channel with no entry runs the agent's own configuration. PUT /api/v0/assets/{asset_id}/agent-config takes the same shape
    #[serde(default)]
    pub channel_overrides: HashMap<String, HashMap<String, serde_json::Value>>,
    /// The agent's own fields, by their camelCase keys
    #[serde(default)]
    pub config: HashMap<String, serde_json::Value>,
    /// The agent's instructions (markdown)
    #[serde(default)]
    pub system_prompt: String,
    /// The voice model each voice channel runs on with this state, on this deployment. A channel the deployment runs no model for is left out
    #[serde(default)]
    pub voice_channels: Vec<AgentVoiceChannelOut>,
}

impl AgentConfigStateOut {
    pub fn builder() -> AgentConfigStateOutBuilder {
        <AgentConfigStateOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentConfigStateOutBuilder {
    channel_overrides: Option<HashMap<String, HashMap<String, serde_json::Value>>>,
    config: Option<HashMap<String, serde_json::Value>>,
    system_prompt: Option<String>,
    voice_channels: Option<Vec<AgentVoiceChannelOut>>,
}

impl AgentConfigStateOutBuilder {
    pub fn channel_overrides(mut self, value: HashMap<String, HashMap<String, serde_json::Value>>) -> Self {
        self.channel_overrides = Some(value);
        self
    }

    pub fn config(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.config = Some(value);
        self
    }

    pub fn system_prompt(mut self, value: impl Into<String>) -> Self {
        self.system_prompt = Some(value.into());
        self
    }

    pub fn voice_channels(mut self, value: Vec<AgentVoiceChannelOut>) -> Self {
        self.voice_channels = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentConfigStateOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`channel_overrides`](AgentConfigStateOutBuilder::channel_overrides)
    /// - [`config`](AgentConfigStateOutBuilder::config)
    /// - [`system_prompt`](AgentConfigStateOutBuilder::system_prompt)
    /// - [`voice_channels`](AgentConfigStateOutBuilder::voice_channels)
    pub fn build(self) -> Result<AgentConfigStateOut, BuildError> {
        Ok(AgentConfigStateOut {
            channel_overrides: self.channel_overrides.ok_or_else(|| BuildError::missing_field("channel_overrides"))?,
            config: self.config.ok_or_else(|| BuildError::missing_field("config"))?,
            system_prompt: self.system_prompt.ok_or_else(|| BuildError::missing_field("system_prompt"))?,
            voice_channels: self.voice_channels.ok_or_else(|| BuildError::missing_field("voice_channels"))?,
        })
    }
}
