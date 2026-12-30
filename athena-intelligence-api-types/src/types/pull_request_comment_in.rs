pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// What to say, in GitHub's Markdown.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestCommentIn {
    /// The comment, in GitHub's Markdown.
    #[serde(default)]
    pub body: String,
}

impl PullRequestCommentIn {
    pub fn builder() -> PullRequestCommentInBuilder {
        <PullRequestCommentInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestCommentInBuilder {
    body: Option<String>,
}

impl PullRequestCommentInBuilder {
    pub fn body(mut self, value: impl Into<String>) -> Self {
        self.body = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestCommentIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`body`](PullRequestCommentInBuilder::body)
    pub fn build(self) -> Result<PullRequestCommentIn, BuildError> {
        Ok(PullRequestCommentIn {
            body: self.body.ok_or_else(|| BuildError::missing_field("body"))?,
        })
    }
}
