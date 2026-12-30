pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A repository the person connected with their own GitHub account.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestRepositoryOut {
    /// Its GitHub catalog: what the pull request routes take.
    #[serde(default)]
    pub catalog_asset_id: String,
    /// The person's GitHub account there: who a write is made as.
    #[serde(default)]
    pub github_login: String,
    /// Whether the person turned on Pull requests in apps for it. The routes of its pull requests refuse while this is false.
    #[serde(default)]
    pub pull_requests_enabled: bool,
    /// owner/name on GitHub.
    #[serde(default)]
    pub repository: String,
}

impl PullRequestRepositoryOut {
    pub fn builder() -> PullRequestRepositoryOutBuilder {
        <PullRequestRepositoryOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestRepositoryOutBuilder {
    catalog_asset_id: Option<String>,
    github_login: Option<String>,
    pull_requests_enabled: Option<bool>,
    repository: Option<String>,
}

impl PullRequestRepositoryOutBuilder {
    pub fn catalog_asset_id(mut self, value: impl Into<String>) -> Self {
        self.catalog_asset_id = Some(value.into());
        self
    }

    pub fn github_login(mut self, value: impl Into<String>) -> Self {
        self.github_login = Some(value.into());
        self
    }

    pub fn pull_requests_enabled(mut self, value: bool) -> Self {
        self.pull_requests_enabled = Some(value);
        self
    }

    pub fn repository(mut self, value: impl Into<String>) -> Self {
        self.repository = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestRepositoryOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`catalog_asset_id`](PullRequestRepositoryOutBuilder::catalog_asset_id)
    /// - [`github_login`](PullRequestRepositoryOutBuilder::github_login)
    /// - [`pull_requests_enabled`](PullRequestRepositoryOutBuilder::pull_requests_enabled)
    /// - [`repository`](PullRequestRepositoryOutBuilder::repository)
    pub fn build(self) -> Result<PullRequestRepositoryOut, BuildError> {
        Ok(PullRequestRepositoryOut {
            catalog_asset_id: self.catalog_asset_id.ok_or_else(|| BuildError::missing_field("catalog_asset_id"))?,
            github_login: self.github_login.ok_or_else(|| BuildError::missing_field("github_login"))?,
            pull_requests_enabled: self.pull_requests_enabled.ok_or_else(|| BuildError::missing_field("pull_requests_enabled"))?,
            repository: self.repository.ok_or_else(|| BuildError::missing_field("repository"))?,
        })
    }
}
