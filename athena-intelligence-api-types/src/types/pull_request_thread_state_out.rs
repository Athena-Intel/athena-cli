pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Whether a review thread is resolved now.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestThreadStateOut {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub is_resolved: bool,
}

impl PullRequestThreadStateOut {
    pub fn builder() -> PullRequestThreadStateOutBuilder {
        <PullRequestThreadStateOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestThreadStateOutBuilder {
    id: Option<String>,
    is_resolved: Option<bool>,
}

impl PullRequestThreadStateOutBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_resolved(mut self, value: bool) -> Self {
        self.is_resolved = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PullRequestThreadStateOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](PullRequestThreadStateOutBuilder::id)
    /// - [`is_resolved`](PullRequestThreadStateOutBuilder::is_resolved)
    pub fn build(self) -> Result<PullRequestThreadStateOut, BuildError> {
        Ok(PullRequestThreadStateOut {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_resolved: self.is_resolved.ok_or_else(|| BuildError::missing_field("is_resolved"))?,
        })
    }
}
