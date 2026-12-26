pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Who is working on a task now, and until when.
/// 
/// A claim is live only while the task is open and its lease has not run
/// out; after that the task reads as nobody's, at once.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TaskClaimOut {
    /// Who holds it: a person, or an agent acting as itself.
    pub claimed_by: TaskAssigneeOut,
    /// When the lease runs out unless its holder renews it.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub expires_at: DateTime<FixedOffset>,
    /// Whether the claim is the caller's own to renew or give back: held by the caller and, when the request names a worker, made by that worker (or with no worker named). The worker that made a claim is never shown.
    #[serde(default)]
    pub is_yours: bool,
}

impl TaskClaimOut {
    pub fn builder() -> TaskClaimOutBuilder {
        <TaskClaimOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaskClaimOutBuilder {
    claimed_by: Option<TaskAssigneeOut>,
    expires_at: Option<DateTime<FixedOffset>>,
    is_yours: Option<bool>,
}

impl TaskClaimOutBuilder {
    pub fn claimed_by(mut self, value: TaskAssigneeOut) -> Self {
        self.claimed_by = Some(value);
        self
    }

    pub fn expires_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn is_yours(mut self, value: bool) -> Self {
        self.is_yours = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TaskClaimOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`claimed_by`](TaskClaimOutBuilder::claimed_by)
    /// - [`expires_at`](TaskClaimOutBuilder::expires_at)
    /// - [`is_yours`](TaskClaimOutBuilder::is_yours)
    pub fn build(self) -> Result<TaskClaimOut, BuildError> {
        Ok(TaskClaimOut {
            claimed_by: self.claimed_by.ok_or_else(|| BuildError::missing_field("claimed_by"))?,
            expires_at: self.expires_at.ok_or_else(|| BuildError::missing_field("expires_at"))?,
            is_yours: self.is_yours.ok_or_else(|| BuildError::missing_field("is_yours"))?,
        })
    }
}
