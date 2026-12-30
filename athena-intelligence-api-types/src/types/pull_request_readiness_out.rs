pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Whether the pull request is a draft now.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestReadinessOut {
    #[serde(default)]
    pub is_draft: bool,
    #[serde(default)]
    pub number: i64,
}

impl PullRequestReadinessOut {
    pub fn builder() -> PullRequestReadinessOutBuilder {
        <PullRequestReadinessOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestReadinessOutBuilder {
    is_draft: Option<bool>,
    number: Option<i64>,
}

impl PullRequestReadinessOutBuilder {
    pub fn is_draft(mut self, value: bool) -> Self {
        self.is_draft = Some(value);
        self
    }

    pub fn number(mut self, value: i64) -> Self {
        self.number = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PullRequestReadinessOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`is_draft`](PullRequestReadinessOutBuilder::is_draft)
    /// - [`number`](PullRequestReadinessOutBuilder::number)
    pub fn build(self) -> Result<PullRequestReadinessOut, BuildError> {
        Ok(PullRequestReadinessOut {
            is_draft: self.is_draft.ok_or_else(|| BuildError::missing_field("is_draft"))?,
            number: self.number.ok_or_else(|| BuildError::missing_field("number"))?,
        })
    }
}
