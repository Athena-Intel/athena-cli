pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A page of the checks on a pull request's newest commit.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestChecksOut {
    #[serde(default)]
    pub checks: Vec<PullRequestCheckOut>,
    /// The commit they ran on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_sha: Option<String>,
    /// Pass as page_token for the next page. Null on the last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_token: Option<String>,
}

impl PullRequestChecksOut {
    pub fn builder() -> PullRequestChecksOutBuilder {
        <PullRequestChecksOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestChecksOutBuilder {
    checks: Option<Vec<PullRequestCheckOut>>,
    head_sha: Option<String>,
    next_page_token: Option<String>,
}

impl PullRequestChecksOutBuilder {
    pub fn checks(mut self, value: Vec<PullRequestCheckOut>) -> Self {
        self.checks = Some(value);
        self
    }

    pub fn head_sha(mut self, value: impl Into<String>) -> Self {
        self.head_sha = Some(value.into());
        self
    }

    pub fn next_page_token(mut self, value: impl Into<String>) -> Self {
        self.next_page_token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestChecksOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`checks`](PullRequestChecksOutBuilder::checks)
    pub fn build(self) -> Result<PullRequestChecksOut, BuildError> {
        Ok(PullRequestChecksOut {
            checks: self.checks.ok_or_else(|| BuildError::missing_field("checks"))?,
            head_sha: self.head_sha,
            next_page_token: self.next_page_token,
        })
    }
}
