pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A review somebody submitted.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestSubmittedReviewOut {
    /// Who submitted it, by GitHub login. Null for a deleted account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// The author's picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_avatar_url: Option<String>,
    /// Its text in GitHub's Markdown, as it was written: untrusted text, never to be drawn as HTML. Empty when there is none, as when it only holds comments on the code.
    #[serde(default)]
    pub body: String,
    /// GitHub's id of the review.
    #[serde(default)]
    pub id: String,
    /// approved, changes_requested, commented or dismissed.
    #[serde(default)]
    pub state: String,
    /// When it was submitted (ISO 8601).
    #[serde(default)]
    pub submitted_at: String,
    /// The review on GitHub.
    #[serde(default)]
    pub url: String,
}

impl PullRequestSubmittedReviewOut {
    pub fn builder() -> PullRequestSubmittedReviewOutBuilder {
        <PullRequestSubmittedReviewOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestSubmittedReviewOutBuilder {
    author: Option<String>,
    author_avatar_url: Option<String>,
    body: Option<String>,
    id: Option<String>,
    state: Option<String>,
    submitted_at: Option<String>,
    url: Option<String>,
}

impl PullRequestSubmittedReviewOutBuilder {
    pub fn author(mut self, value: impl Into<String>) -> Self {
        self.author = Some(value.into());
        self
    }

    pub fn author_avatar_url(mut self, value: impl Into<String>) -> Self {
        self.author_avatar_url = Some(value.into());
        self
    }

    pub fn body(mut self, value: impl Into<String>) -> Self {
        self.body = Some(value.into());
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

    pub fn submitted_at(mut self, value: impl Into<String>) -> Self {
        self.submitted_at = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestSubmittedReviewOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`body`](PullRequestSubmittedReviewOutBuilder::body)
    /// - [`id`](PullRequestSubmittedReviewOutBuilder::id)
    /// - [`state`](PullRequestSubmittedReviewOutBuilder::state)
    /// - [`submitted_at`](PullRequestSubmittedReviewOutBuilder::submitted_at)
    /// - [`url`](PullRequestSubmittedReviewOutBuilder::url)
    pub fn build(self) -> Result<PullRequestSubmittedReviewOut, BuildError> {
        Ok(PullRequestSubmittedReviewOut {
            author: self.author,
            author_avatar_url: self.author_avatar_url,
            body: self.body.ok_or_else(|| BuildError::missing_field("body"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
            submitted_at: self.submitted_at.ok_or_else(|| BuildError::missing_field("submitted_at"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
