pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A person or a team whose review is asked for and not given yet.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestRequestedReviewerOut {
    /// Their picture. Null when GitHub gives none, as for most teams.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub is_team: bool,
    /// A person's GitHub login, or a team's name.
    #[serde(default)]
    pub name: String,
}

impl PullRequestRequestedReviewerOut {
    pub fn builder() -> PullRequestRequestedReviewerOutBuilder {
        <PullRequestRequestedReviewerOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestRequestedReviewerOutBuilder {
    avatar_url: Option<String>,
    is_team: Option<bool>,
    name: Option<String>,
}

impl PullRequestRequestedReviewerOutBuilder {
    pub fn avatar_url(mut self, value: impl Into<String>) -> Self {
        self.avatar_url = Some(value.into());
        self
    }

    pub fn is_team(mut self, value: bool) -> Self {
        self.is_team = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestRequestedReviewerOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`is_team`](PullRequestRequestedReviewerOutBuilder::is_team)
    /// - [`name`](PullRequestRequestedReviewerOutBuilder::name)
    pub fn build(self) -> Result<PullRequestRequestedReviewerOut, BuildError> {
        Ok(PullRequestRequestedReviewerOut {
            avatar_url: self.avatar_url,
            is_team: self.is_team.ok_or_else(|| BuildError::missing_field("is_team"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
