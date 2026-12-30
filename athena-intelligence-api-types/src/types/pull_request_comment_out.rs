pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A comment on a pull request, or in one of its review threads.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestCommentOut {
    /// Who wrote it, by GitHub login. Null for a deleted account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// The author's picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_avatar_url: Option<String>,
    /// The comment in GitHub's Markdown, as it was written: untrusted text, never to be drawn as HTML.
    #[serde(default)]
    pub body: String,
    /// When it was written (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    /// GitHub's id of the comment.
    #[serde(default)]
    pub id: String,
    /// When it last changed (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
    /// The comment on GitHub.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl PullRequestCommentOut {
    pub fn builder() -> PullRequestCommentOutBuilder {
        <PullRequestCommentOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestCommentOutBuilder {
    author: Option<String>,
    author_avatar_url: Option<String>,
    body: Option<String>,
    created_at: Option<String>,
    id: Option<String>,
    updated_at: Option<String>,
    url: Option<String>,
}

impl PullRequestCommentOutBuilder {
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

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestCommentOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`body`](PullRequestCommentOutBuilder::body)
    /// - [`id`](PullRequestCommentOutBuilder::id)
    pub fn build(self) -> Result<PullRequestCommentOut, BuildError> {
        Ok(PullRequestCommentOut {
            author: self.author,
            author_avatar_url: self.author_avatar_url,
            body: self.body.ok_or_else(|| BuildError::missing_field("body"))?,
            created_at: self.created_at,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            updated_at: self.updated_at,
            url: self.url,
        })
    }
}
