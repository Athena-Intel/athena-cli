pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A page of a pull request's commits, oldest first.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestCommitsOut {
    #[serde(default)]
    pub commits: Vec<PullRequestCommitOut>,
    /// Pass as page_token for the next page. Null on the last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_token: Option<String>,
}

impl PullRequestCommitsOut {
    pub fn builder() -> PullRequestCommitsOutBuilder {
        <PullRequestCommitsOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestCommitsOutBuilder {
    commits: Option<Vec<PullRequestCommitOut>>,
    next_page_token: Option<String>,
}

impl PullRequestCommitsOutBuilder {
    pub fn commits(mut self, value: Vec<PullRequestCommitOut>) -> Self {
        self.commits = Some(value);
        self
    }

    pub fn next_page_token(mut self, value: impl Into<String>) -> Self {
        self.next_page_token = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestCommitsOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`commits`](PullRequestCommitsOutBuilder::commits)
    pub fn build(self) -> Result<PullRequestCommitsOut, BuildError> {
        Ok(PullRequestCommitsOut {
            commits: self.commits.ok_or_else(|| BuildError::missing_field("commits"))?,
            next_page_token: self.next_page_token,
        })
    }
}
