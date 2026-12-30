pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An item kept elsewhere that a task is linked to.
/// 
/// A pull request, an issue, a thread. What its system last said of it is
/// null until that system has spoken.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TaskExternalRefOut {
    /// How many of its checks failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checks_failed: Option<i64>,
    /// How many of its checks passed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checks_passed: Option<i64>,
    /// The link's own id.
    #[serde(default)]
    pub id: String,
    /// A short name for the item, such as acme/app#12.
    #[serde(default)]
    pub label: String,
    /// Where the item stands there: open, draft, merged or closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifecycle: Option<String>,
    /// The system that keeps the item, such as github.
    #[serde(default)]
    pub provider: String,
    /// tracks, mirrors or conversation.
    #[serde(default)]
    pub relation: String,
    /// Its reviewers' overall verdict, when it has reviews.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub review_verdict: Option<String>,
    /// When the link or what its system said of it last changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub updated_at: Option<DateTime<FixedOffset>>,
    /// The item's address.
    #[serde(default)]
    pub url: String,
}

impl TaskExternalRefOut {
    pub fn builder() -> TaskExternalRefOutBuilder {
        <TaskExternalRefOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaskExternalRefOutBuilder {
    checks_failed: Option<i64>,
    checks_passed: Option<i64>,
    id: Option<String>,
    label: Option<String>,
    lifecycle: Option<String>,
    provider: Option<String>,
    relation: Option<String>,
    review_verdict: Option<String>,
    updated_at: Option<DateTime<FixedOffset>>,
    url: Option<String>,
}

impl TaskExternalRefOutBuilder {
    pub fn checks_failed(mut self, value: i64) -> Self {
        self.checks_failed = Some(value);
        self
    }

    pub fn checks_passed(mut self, value: i64) -> Self {
        self.checks_passed = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn lifecycle(mut self, value: impl Into<String>) -> Self {
        self.lifecycle = Some(value.into());
        self
    }

    pub fn provider(mut self, value: impl Into<String>) -> Self {
        self.provider = Some(value.into());
        self
    }

    pub fn relation(mut self, value: impl Into<String>) -> Self {
        self.relation = Some(value.into());
        self
    }

    pub fn review_verdict(mut self, value: impl Into<String>) -> Self {
        self.review_verdict = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TaskExternalRefOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](TaskExternalRefOutBuilder::id)
    /// - [`label`](TaskExternalRefOutBuilder::label)
    /// - [`provider`](TaskExternalRefOutBuilder::provider)
    /// - [`relation`](TaskExternalRefOutBuilder::relation)
    /// - [`url`](TaskExternalRefOutBuilder::url)
    pub fn build(self) -> Result<TaskExternalRefOut, BuildError> {
        Ok(TaskExternalRefOut {
            checks_failed: self.checks_failed,
            checks_passed: self.checks_passed,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            label: self.label.ok_or_else(|| BuildError::missing_field("label"))?,
            lifecycle: self.lifecycle,
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            relation: self.relation.ok_or_else(|| BuildError::missing_field("relation"))?,
            review_verdict: self.review_verdict,
            updated_at: self.updated_at,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
