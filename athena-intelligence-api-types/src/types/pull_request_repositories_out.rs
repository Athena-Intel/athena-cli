pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A page of the person's own repositories, by name.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestRepositoriesOut {
    /// Pass as page_token for the next page. Null on the last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_token: Option<String>,
    #[serde(default)]
    pub repositories: Vec<PullRequestRepositoryOut>,
}

impl PullRequestRepositoriesOut {
    pub fn builder() -> PullRequestRepositoriesOutBuilder {
        <PullRequestRepositoriesOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestRepositoriesOutBuilder {
    next_page_token: Option<String>,
    repositories: Option<Vec<PullRequestRepositoryOut>>,
}

impl PullRequestRepositoriesOutBuilder {
    pub fn next_page_token(mut self, value: impl Into<String>) -> Self {
        self.next_page_token = Some(value.into());
        self
    }

    pub fn repositories(mut self, value: Vec<PullRequestRepositoryOut>) -> Self {
        self.repositories = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PullRequestRepositoriesOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`repositories`](PullRequestRepositoriesOutBuilder::repositories)
    pub fn build(self) -> Result<PullRequestRepositoriesOut, BuildError> {
        Ok(PullRequestRepositoriesOut {
            next_page_token: self.next_page_token,
            repositories: self.repositories.ok_or_else(|| BuildError::missing_field("repositories"))?,
        })
    }
}
