pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One file a pull request changes.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestFileOut {
    /// Lines added.
    #[serde(default)]
    pub additions: i64,
    /// Lines removed.
    #[serde(default)]
    pub deletions: i64,
    /// The change as a unified diff without its file header. Null for a binary file, one GitHub finds too large to show, and one past the characters a page holds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patch: Option<String>,
    /// Whether patch was cut, or left out, for its size.
    #[serde(default)]
    pub patch_truncated: bool,
    /// The file's path in the repository.
    #[serde(default)]
    pub path: String,
    /// Its path before, when it was renamed; else null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_path: Option<String>,
    /// added, removed, modified, renamed, copied, changed or unchanged, as GitHub says.
    #[serde(default)]
    pub status: String,
    /// The file on GitHub.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl PullRequestFileOut {
    pub fn builder() -> PullRequestFileOutBuilder {
        <PullRequestFileOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestFileOutBuilder {
    additions: Option<i64>,
    deletions: Option<i64>,
    patch: Option<String>,
    patch_truncated: Option<bool>,
    path: Option<String>,
    previous_path: Option<String>,
    status: Option<String>,
    url: Option<String>,
}

impl PullRequestFileOutBuilder {
    pub fn additions(mut self, value: i64) -> Self {
        self.additions = Some(value);
        self
    }

    pub fn deletions(mut self, value: i64) -> Self {
        self.deletions = Some(value);
        self
    }

    pub fn patch(mut self, value: impl Into<String>) -> Self {
        self.patch = Some(value.into());
        self
    }

    pub fn patch_truncated(mut self, value: bool) -> Self {
        self.patch_truncated = Some(value);
        self
    }

    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn previous_path(mut self, value: impl Into<String>) -> Self {
        self.previous_path = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestFileOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`additions`](PullRequestFileOutBuilder::additions)
    /// - [`deletions`](PullRequestFileOutBuilder::deletions)
    /// - [`patch_truncated`](PullRequestFileOutBuilder::patch_truncated)
    /// - [`path`](PullRequestFileOutBuilder::path)
    /// - [`status`](PullRequestFileOutBuilder::status)
    pub fn build(self) -> Result<PullRequestFileOut, BuildError> {
        Ok(PullRequestFileOut {
            additions: self.additions.ok_or_else(|| BuildError::missing_field("additions"))?,
            deletions: self.deletions.ok_or_else(|| BuildError::missing_field("deletions"))?,
            patch: self.patch,
            patch_truncated: self.patch_truncated.ok_or_else(|| BuildError::missing_field("patch_truncated"))?,
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            previous_path: self.previous_path,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            url: self.url,
        })
    }
}
