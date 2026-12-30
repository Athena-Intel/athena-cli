pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The review that was submitted.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestReviewOut {
    /// The commit it is of.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_sha: Option<String>,
    /// GitHub's id of the review.
    #[serde(default)]
    pub id: String,
    /// approved, changes_requested or commented.
    #[serde(default)]
    pub state: String,
    /// The review on GitHub.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl PullRequestReviewOut {
    pub fn builder() -> PullRequestReviewOutBuilder {
        <PullRequestReviewOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestReviewOutBuilder {
    head_sha: Option<String>,
    id: Option<String>,
    state: Option<String>,
    url: Option<String>,
}

impl PullRequestReviewOutBuilder {
    pub fn head_sha(mut self, value: impl Into<String>) -> Self {
        self.head_sha = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestReviewOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PullRequestReviewOutBuilder::id)
    /// - [`state`](PullRequestReviewOutBuilder::state)
    pub fn build(self) -> Result<PullRequestReviewOut, BuildError> {
        Ok(PullRequestReviewOut {
            head_sha: self.head_sha,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
            url: self.url,
        })
    }
}
