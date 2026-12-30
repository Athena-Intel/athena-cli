pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PullRequestReviewIn {
    /// The review's text, in GitHub's Markdown. Needed to request changes and to comment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// The commit the person read, as a listing's head_sha gave it. When the pull request has newer commits nothing is submitted (409 head_moved). Leave it out to review whatever is newest.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_sha: Option<String>,
    /// What the review says.
    pub verdict: PullRequestReviewInVerdict,
}

impl PullRequestReviewIn {
    pub fn builder() -> PullRequestReviewInBuilder {
        <PullRequestReviewInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestReviewInBuilder {
    body: Option<String>,
    head_sha: Option<String>,
    verdict: Option<PullRequestReviewInVerdict>,
}

impl PullRequestReviewInBuilder {
    pub fn body(mut self, value: impl Into<String>) -> Self {
        self.body = Some(value.into());
        self
    }

    pub fn head_sha(mut self, value: impl Into<String>) -> Self {
        self.head_sha = Some(value.into());
        self
    }

    pub fn verdict(mut self, value: PullRequestReviewInVerdict) -> Self {
        self.verdict = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PullRequestReviewIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`verdict`](PullRequestReviewInBuilder::verdict)
    pub fn build(self) -> Result<PullRequestReviewIn, BuildError> {
        Ok(PullRequestReviewIn {
            body: self.body,
            head_sha: self.head_sha,
            verdict: self.verdict.ok_or_else(|| BuildError::missing_field("verdict"))?,
        })
    }
}

