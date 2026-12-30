pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One field the draft changed since the agent was published.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgentConfigUnpublishedChangeOut {
    /// The field: a config key, systemPrompt, or channelOverrides.<channel>.<field>
    #[serde(default)]
    pub path: String,
    /// What changed, published to draft
    #[serde(default)]
    pub summary: String,
}

impl AgentConfigUnpublishedChangeOut {
    pub fn builder() -> AgentConfigUnpublishedChangeOutBuilder {
        <AgentConfigUnpublishedChangeOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentConfigUnpublishedChangeOutBuilder {
    path: Option<String>,
    summary: Option<String>,
}

impl AgentConfigUnpublishedChangeOutBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn summary(mut self, value: impl Into<String>) -> Self {
        self.summary = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AgentConfigUnpublishedChangeOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`path`](AgentConfigUnpublishedChangeOutBuilder::path)
    /// - [`summary`](AgentConfigUnpublishedChangeOutBuilder::summary)
    pub fn build(self) -> Result<AgentConfigUnpublishedChangeOut, BuildError> {
        Ok(AgentConfigUnpublishedChangeOut {
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            summary: self.summary.ok_or_else(|| BuildError::missing_field("summary"))?,
        })
    }
}
