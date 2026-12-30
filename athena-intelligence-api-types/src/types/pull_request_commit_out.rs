pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One commit of a pull request.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestCommitOut {
    /// Who wrote it: their GitHub login, or the name in the commit when it is of no GitHub account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// The author's picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author_avatar_url: Option<String>,
    /// What its checks come to together. Null when it has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checks_state: Option<PullRequestCommitOutChecksState>,
    /// When it was committed (ISO 8601).
    #[serde(default)]
    pub committed_at: String,
    /// Its message's first line, which GitHub cuts when it is long.
    #[serde(default)]
    pub headline: String,
    #[serde(default)]
    pub sha: String,
    /// The commit on GitHub.
    #[serde(default)]
    pub url: String,
}

impl PullRequestCommitOut {
    pub fn builder() -> PullRequestCommitOutBuilder {
        <PullRequestCommitOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestCommitOutBuilder {
    author: Option<String>,
    author_avatar_url: Option<String>,
    checks_state: Option<PullRequestCommitOutChecksState>,
    committed_at: Option<String>,
    headline: Option<String>,
    sha: Option<String>,
    url: Option<String>,
}

impl PullRequestCommitOutBuilder {
    pub fn author(mut self, value: impl Into<String>) -> Self {
        self.author = Some(value.into());
        self
    }

    pub fn author_avatar_url(mut self, value: impl Into<String>) -> Self {
        self.author_avatar_url = Some(value.into());
        self
    }

    pub fn checks_state(mut self, value: PullRequestCommitOutChecksState) -> Self {
        self.checks_state = Some(value);
        self
    }

    pub fn committed_at(mut self, value: impl Into<String>) -> Self {
        self.committed_at = Some(value.into());
        self
    }

    pub fn headline(mut self, value: impl Into<String>) -> Self {
        self.headline = Some(value.into());
        self
    }

    pub fn sha(mut self, value: impl Into<String>) -> Self {
        self.sha = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestCommitOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`committed_at`](PullRequestCommitOutBuilder::committed_at)
    /// - [`headline`](PullRequestCommitOutBuilder::headline)
    /// - [`sha`](PullRequestCommitOutBuilder::sha)
    /// - [`url`](PullRequestCommitOutBuilder::url)
    pub fn build(self) -> Result<PullRequestCommitOut, BuildError> {
        Ok(PullRequestCommitOut {
            author: self.author,
            author_avatar_url: self.author_avatar_url,
            checks_state: self.checks_state,
            committed_at: self.committed_at.ok_or_else(|| BuildError::missing_field("committed_at"))?,
            headline: self.headline.ok_or_else(|| BuildError::missing_field("headline"))?,
            sha: self.sha.ok_or_else(|| BuildError::missing_field("sha"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
