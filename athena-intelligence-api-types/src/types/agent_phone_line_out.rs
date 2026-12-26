pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// What a collab agent's phone line answers calls on.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AgentPhoneLineOut {
    /// The model the line answers on; null unless it was read
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The model a publish would give the line now
    #[serde(default)]
    pub model_after_publish: String,
    /// That model's name
    #[serde(default)]
    pub model_after_publish_label: String,
    /// That model's name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_label: Option<String>,
    /// current: the line answers on the model a publish would write. publish_changes_model: it answers on model, as written when the agent was last published or its number attached, and publishing the agent again moves it to model_after_publish. not_routed: no routing rule of this deployment answers the number for this agent (voice is off in the published configuration, or the agent was not published since the number was attached). unknown: the line's routing could not be read just now
    pub state: AgentPhoneLineOutState,
}

impl AgentPhoneLineOut {
    pub fn builder() -> AgentPhoneLineOutBuilder {
        <AgentPhoneLineOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentPhoneLineOutBuilder {
    model: Option<String>,
    model_after_publish: Option<String>,
    model_after_publish_label: Option<String>,
    model_label: Option<String>,
    state: Option<AgentPhoneLineOutState>,
}

impl AgentPhoneLineOutBuilder {
    pub fn model(mut self, value: impl Into<String>) -> Self {
        self.model = Some(value.into());
        self
    }

    pub fn model_after_publish(mut self, value: impl Into<String>) -> Self {
        self.model_after_publish = Some(value.into());
        self
    }

    pub fn model_after_publish_label(mut self, value: impl Into<String>) -> Self {
        self.model_after_publish_label = Some(value.into());
        self
    }

    pub fn model_label(mut self, value: impl Into<String>) -> Self {
        self.model_label = Some(value.into());
        self
    }

    pub fn state(mut self, value: AgentPhoneLineOutState) -> Self {
        self.state = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentPhoneLineOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`model_after_publish`](AgentPhoneLineOutBuilder::model_after_publish)
    /// - [`model_after_publish_label`](AgentPhoneLineOutBuilder::model_after_publish_label)
    /// - [`state`](AgentPhoneLineOutBuilder::state)
    pub fn build(self) -> Result<AgentPhoneLineOut, BuildError> {
        Ok(AgentPhoneLineOut {
            model: self.model,
            model_after_publish: self.model_after_publish.ok_or_else(|| BuildError::missing_field("model_after_publish"))?,
            model_after_publish_label: self.model_after_publish_label.ok_or_else(|| BuildError::missing_field("model_after_publish_label"))?,
            model_label: self.model_label,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
        })
    }
}
