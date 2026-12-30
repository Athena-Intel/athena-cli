pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A page of a pull request's review threads.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestReviewThreadsOut {
    /// The pull request's newest commit: name it on a review.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_sha: Option<String>,
    /// Pass as page_token for the next page. Null on the last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_token: Option<String>,
    #[serde(default)]
    pub threads: Vec<PullRequestReviewThreadOut>,
}

impl PullRequestReviewThreadsOut {
    pub fn builder() -> PullRequestReviewThreadsOutBuilder {
        <PullRequestReviewThreadsOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestReviewThreadsOutBuilder {
    head_sha: Option<String>,
    next_page_token: Option<String>,
    threads: Option<Vec<PullRequestReviewThreadOut>>,
}

impl PullRequestReviewThreadsOutBuilder {
    pub fn head_sha(mut self, value: impl Into<String>) -> Self {
        self.head_sha = Some(value.into());
        self
    }

    pub fn next_page_token(mut self, value: impl Into<String>) -> Self {
        self.next_page_token = Some(value.into());
        self
    }

    pub fn threads(mut self, value: Vec<PullRequestReviewThreadOut>) -> Self {
        self.threads = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PullRequestReviewThreadsOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`threads`](PullRequestReviewThreadsOutBuilder::threads)
    pub fn build(self) -> Result<PullRequestReviewThreadsOut, BuildError> {
        Ok(PullRequestReviewThreadsOut {
            head_sha: self.head_sha,
            next_page_token: self.next_page_token,
            threads: self.threads.ok_or_else(|| BuildError::missing_field("threads"))?,
        })
    }
}
