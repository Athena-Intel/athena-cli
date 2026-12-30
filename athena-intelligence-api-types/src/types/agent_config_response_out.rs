pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Response model for reading a collab agent's configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AgentConfigResponseOut {
    /// ID of the collab agent
    #[serde(default)]
    pub asset_id: String,
    /// Type of the asset: collab_agent
    #[serde(default)]
    pub asset_type: String,
    /// The live draft, the one the Athena editor shows and PUT writes. Null for a caller who can view a published agent but not edit it: they read its publication only
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draft: Option<AgentConfigStateOut>,
    /// Whether the agent has a published version
    #[serde(default)]
    pub is_published: bool,
    /// What the agent's phone number answers calls on. Null for an agent with no phone number, and where phone calls are not set up
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone_line: Option<AgentPhoneLineOut>,
    /// The published configuration, the one the agent's runs use. Null for an agent never published, whose runs use its draft
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published: Option<AgentConfigStateOut>,
    /// Title of the asset
    #[serde(default)]
    pub title: String,
    /// Every field the draft changed since the publish; empty when nothing did. Null unless both the draft and the published configuration are returned
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unpublished_changes: Option<Vec<AgentConfigUnpublishedChangeOut>>,
}

impl AgentConfigResponseOut {
    pub fn builder() -> AgentConfigResponseOutBuilder {
        <AgentConfigResponseOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentConfigResponseOutBuilder {
    asset_id: Option<String>,
    asset_type: Option<String>,
    draft: Option<AgentConfigStateOut>,
    is_published: Option<bool>,
    phone_line: Option<AgentPhoneLineOut>,
    published: Option<AgentConfigStateOut>,
    title: Option<String>,
    unpublished_changes: Option<Vec<AgentConfigUnpublishedChangeOut>>,
}

impl AgentConfigResponseOutBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn asset_type(mut self, value: impl Into<String>) -> Self {
        self.asset_type = Some(value.into());
        self
    }

    pub fn draft(mut self, value: AgentConfigStateOut) -> Self {
        self.draft = Some(value);
        self
    }

    pub fn is_published(mut self, value: bool) -> Self {
        self.is_published = Some(value);
        self
    }

    pub fn phone_line(mut self, value: AgentPhoneLineOut) -> Self {
        self.phone_line = Some(value);
        self
    }

    pub fn published(mut self, value: AgentConfigStateOut) -> Self {
        self.published = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn unpublished_changes(mut self, value: Vec<AgentConfigUnpublishedChangeOut>) -> Self {
        self.unpublished_changes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentConfigResponseOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](AgentConfigResponseOutBuilder::asset_id)
    /// - [`asset_type`](AgentConfigResponseOutBuilder::asset_type)
    /// - [`is_published`](AgentConfigResponseOutBuilder::is_published)
    /// - [`title`](AgentConfigResponseOutBuilder::title)
    pub fn build(self) -> Result<AgentConfigResponseOut, BuildError> {
        Ok(AgentConfigResponseOut {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            asset_type: self.asset_type.ok_or_else(|| BuildError::missing_field("asset_type"))?,
            draft: self.draft,
            is_published: self.is_published.ok_or_else(|| BuildError::missing_field("is_published"))?,
            phone_line: self.phone_line,
            published: self.published,
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
            unpublished_changes: self.unpublished_changes,
        })
    }
}
