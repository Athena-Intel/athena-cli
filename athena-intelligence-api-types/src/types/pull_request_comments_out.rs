pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A page of a pull request's conversation, oldest first.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestCommentsOut {
    #[serde(default)]
    pub comments: Vec<PullRequestCommentOut>,
    /// Pass as page_token for the next page. Null on the last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_token: Option<String>,
}

impl PullRequestCommentsOut {
    pub fn builder() -> PullRequestCommentsOutBuilder {
        <PullRequestCommentsOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestCommentsOutBuilder {
    comments: Option<Vec<PullRequestCommentOut>>,
    next_page_token: Option<String>,
}

impl PullRequestCommentsOutBuilder {
    pub fn comments(mut self, value: Vec<PullRequestCommentOut>) -> Self {
        self.comments = Some(value);
        self
    }

    pub fn next_page_token(mut self, value: impl Into<String>) -> Self {
        self.next_page_token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestCommentsOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`comments`](PullRequestCommentsOutBuilder::comments)
    pub fn build(self) -> Result<PullRequestCommentsOut, BuildError> {
        Ok(PullRequestCommentsOut {
            comments: self.comments.ok_or_else(|| BuildError::missing_field("comments"))?,
            next_page_token: self.next_page_token,
        })
    }
}
