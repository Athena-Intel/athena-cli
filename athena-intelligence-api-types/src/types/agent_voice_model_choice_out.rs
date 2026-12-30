pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A voice model a channel may store that this deployment runs.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgentVoiceModelChoiceOut {
    /// Model ID, as channel_overrides.<channel>.model takes it
    #[serde(default)]
    pub id: String,
    /// The model's name
    #[serde(default)]
    pub label: String,
}

impl AgentVoiceModelChoiceOut {
    pub fn builder() -> AgentVoiceModelChoiceOutBuilder {
        <AgentVoiceModelChoiceOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentVoiceModelChoiceOutBuilder {
    id: Option<String>,
    label: Option<String>,
}

impl AgentVoiceModelChoiceOutBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AgentVoiceModelChoiceOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](AgentVoiceModelChoiceOutBuilder::id)
    /// - [`label`](AgentVoiceModelChoiceOutBuilder::label)
    pub fn build(self) -> Result<AgentVoiceModelChoiceOut, BuildError> {
        Ok(AgentVoiceModelChoiceOut {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            label: self.label.ok_or_else(|| BuildError::missing_field("label"))?,
        })
    }
}
