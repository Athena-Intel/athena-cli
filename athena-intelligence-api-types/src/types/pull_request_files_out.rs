pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A page of the files a pull request changes.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestFilesOut {
    #[serde(default)]
    pub files: Vec<PullRequestFileOut>,
    /// The commit the files were listed at: name it on a review.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_sha: Option<String>,
    /// Pass as page_token for the next page. Null on the last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_page_token: Option<String>,
}

impl PullRequestFilesOut {
    pub fn builder() -> PullRequestFilesOutBuilder {
        <PullRequestFilesOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestFilesOutBuilder {
    files: Option<Vec<PullRequestFileOut>>,
    head_sha: Option<String>,
    next_page_token: Option<String>,
}

impl PullRequestFilesOutBuilder {
    pub fn files(mut self, value: Vec<PullRequestFileOut>) -> Self {
        self.files = Some(value);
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

    /// Consumes the builder and constructs a [`PullRequestFilesOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`files`](PullRequestFilesOutBuilder::files)
    pub fn build(self) -> Result<PullRequestFilesOut, BuildError> {
        Ok(PullRequestFilesOut {
            files: self.files.ok_or_else(|| BuildError::missing_field("files"))?,
            head_sha: self.head_sha,
            next_page_token: self.next_page_token,
        })
    }
}
