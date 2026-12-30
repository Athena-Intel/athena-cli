pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A label on a pull request.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestLabelOut {
    /// Six hexadecimal digits, without a leading #.
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub name: String,
}

impl PullRequestLabelOut {
    pub fn builder() -> PullRequestLabelOutBuilder {
        <PullRequestLabelOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestLabelOutBuilder {
    color: Option<String>,
    name: Option<String>,
}

impl PullRequestLabelOutBuilder {
    pub fn color(mut self, value: impl Into<String>) -> Self {
        self.color = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestLabelOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`color`](PullRequestLabelOutBuilder::color)
    /// - [`name`](PullRequestLabelOutBuilder::name)
    pub fn build(self) -> Result<PullRequestLabelOut, BuildError> {
        Ok(PullRequestLabelOut {
            color: self.color.ok_or_else(|| BuildError::missing_field("color"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
