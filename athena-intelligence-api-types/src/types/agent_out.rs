pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An agent the caller can open.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgentOut {
    /// Whether the caller may edit it.
    #[serde(default)]
    pub can_edit: bool,
    /// When it was made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<FixedOffset>>,
    /// Who created it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by: Option<AssetCreatorOut>,
    /// What it says it is for: a published agent's as it was published. Null when it says nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The agent's asset id.
    #[serde(default)]
    pub id: String,
    /// Whether it is one of the caller's favorites.
    #[serde(default)]
    pub is_favorited: bool,
    /// Whether it has a published version; false for a draft.
    #[serde(default)]
    pub is_published: bool,
    /// The agent's name, as Athena lists it.
    #[serde(default)]
    pub name: String,
    /// When it last changed. For a caller who reads only what was published, when that was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<FixedOffset>>,
}

impl AgentOut {
    pub fn builder() -> AgentOutBuilder {
        <AgentOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentOutBuilder {
    can_edit: Option<bool>,
    created_at: Option<DateTime<FixedOffset>>,
    created_by: Option<AssetCreatorOut>,
    description: Option<String>,
    id: Option<String>,
    is_favorited: Option<bool>,
    is_published: Option<bool>,
    name: Option<String>,
    updated_at: Option<DateTime<FixedOffset>>,
}

impl AgentOutBuilder {
    pub fn can_edit(mut self, value: bool) -> Self {
        self.can_edit = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn created_by(mut self, value: AssetCreatorOut) -> Self {
        self.created_by = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_favorited(mut self, value: bool) -> Self {
        self.is_favorited = Some(value);
        self
    }

    pub fn is_published(mut self, value: bool) -> Self {
        self.is_published = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AgentOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`can_edit`](AgentOutBuilder::can_edit)
    /// - [`id`](AgentOutBuilder::id)
    /// - [`is_favorited`](AgentOutBuilder::is_favorited)
    /// - [`is_published`](AgentOutBuilder::is_published)
    /// - [`name`](AgentOutBuilder::name)
    pub fn build(self) -> Result<AgentOut, BuildError> {
        Ok(AgentOut {
            can_edit: self.can_edit.ok_or_else(|| BuildError::missing_field("can_edit"))?,
            created_at: self.created_at,
            created_by: self.created_by,
            description: self.description,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_favorited: self.is_favorited.ok_or_else(|| BuildError::missing_field("is_favorited"))?,
            is_published: self.is_published.ok_or_else(|| BuildError::missing_field("is_published"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            updated_at: self.updated_at,
        })
    }
}
