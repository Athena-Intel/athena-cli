pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The voice model one voice channel of an agent runs on.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AgentVoiceChannelOut {
    /// Channel ID: default_voice (voice in chat), voice (phone calls), meetings, mobile_app_voice, or a custom voice channel's ID
    #[serde(default)]
    pub channel: String,
    /// The models a write may store on this channel that this deployment runs; empty where the model is not settable per agent
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choices: Option<Vec<AgentVoiceModelChoiceOut>>,
    /// The model a session or call on this channel runs on. For voice in chat: when the person starting the session picks no other. For the phone channel: what a call started now resolves to; the agent's inbound line answers on phone_line.model
    #[serde(default)]
    pub model: String,
    /// The model's name
    #[serde(default)]
    pub model_label: String,
    /// Whether a model stored on this channel is applied on this deployment. False for phone calls and meetings where the deployment runs one voice model for all of them
    #[serde(default)]
    pub settable_per_agent: bool,
    /// Where the model comes from: agent when it is the one stored on this agent's channel, deployment when it is the deployment's own
    pub source: AgentVoiceChannelOutSource,
    /// The model the channel stores; null when it stores none
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stored_model: Option<String>,
    /// chat_voice for voice in chat; calls for every call channel
    pub surface: AgentVoiceChannelOutSurface,
}

impl AgentVoiceChannelOut {
    pub fn builder() -> AgentVoiceChannelOutBuilder {
        <AgentVoiceChannelOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentVoiceChannelOutBuilder {
    channel: Option<String>,
    choices: Option<Vec<AgentVoiceModelChoiceOut>>,
    model: Option<String>,
    model_label: Option<String>,
    settable_per_agent: Option<bool>,
    source: Option<AgentVoiceChannelOutSource>,
    stored_model: Option<String>,
    surface: Option<AgentVoiceChannelOutSurface>,
}

impl AgentVoiceChannelOutBuilder {
    pub fn channel(mut self, value: impl Into<String>) -> Self {
        self.channel = Some(value.into());
        self
    }

    pub fn choices(mut self, value: Vec<AgentVoiceModelChoiceOut>) -> Self {
        self.choices = Some(value);
        self
    }

    pub fn model(mut self, value: impl Into<String>) -> Self {
        self.model = Some(value.into());
        self
    }

    pub fn model_label(mut self, value: impl Into<String>) -> Self {
        self.model_label = Some(value.into());
        self
    }

    pub fn settable_per_agent(mut self, value: bool) -> Self {
        self.settable_per_agent = Some(value);
        self
    }

    pub fn source(mut self, value: AgentVoiceChannelOutSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn stored_model(mut self, value: impl Into<String>) -> Self {
        self.stored_model = Some(value.into());
        self
    }

    pub fn surface(mut self, value: AgentVoiceChannelOutSurface) -> Self {
        self.surface = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentVoiceChannelOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`channel`](AgentVoiceChannelOutBuilder::channel)
    /// - [`model`](AgentVoiceChannelOutBuilder::model)
    /// - [`model_label`](AgentVoiceChannelOutBuilder::model_label)
    /// - [`settable_per_agent`](AgentVoiceChannelOutBuilder::settable_per_agent)
    /// - [`source`](AgentVoiceChannelOutBuilder::source)
    /// - [`surface`](AgentVoiceChannelOutBuilder::surface)
    pub fn build(self) -> Result<AgentVoiceChannelOut, BuildError> {
        Ok(AgentVoiceChannelOut {
            channel: self.channel.ok_or_else(|| BuildError::missing_field("channel"))?,
            choices: self.choices,
            model: self.model.ok_or_else(|| BuildError::missing_field("model"))?,
            model_label: self.model_label.ok_or_else(|| BuildError::missing_field("model_label"))?,
            settable_per_agent: self.settable_per_agent.ok_or_else(|| BuildError::missing_field("settable_per_agent"))?,
            source: self.source.ok_or_else(|| BuildError::missing_field("source"))?,
            stored_model: self.stored_model,
            surface: self.surface.ok_or_else(|| BuildError::missing_field("surface"))?,
        })
    }
}
