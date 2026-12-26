pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Why a task waits on a person: it is open, not ready, and nobody can claim it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TaskHoldOut {
    /// When it was held.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub held_at: DateTime<FixedOffset>,
    /// Who held it (a person or an agent).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held_by: Option<TaskAssigneeOut>,
    /// What sort of wait it is, in one short word: needs_input, awaiting_approval, failed (a worker gave it up), or the holder's own.
    #[serde(default)]
    pub kind: String,
    /// What the task waits for, in one line.
    #[serde(default)]
    pub reason: String,
}

impl TaskHoldOut {
    pub fn builder() -> TaskHoldOutBuilder {
        <TaskHoldOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaskHoldOutBuilder {
    held_at: Option<DateTime<FixedOffset>>,
    held_by: Option<TaskAssigneeOut>,
    kind: Option<String>,
    reason: Option<String>,
}

impl TaskHoldOutBuilder {
    pub fn held_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.held_at = Some(value);
        self
    }

    pub fn held_by(mut self, value: TaskAssigneeOut) -> Self {
        self.held_by = Some(value);
        self
    }

    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TaskHoldOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`held_at`](TaskHoldOutBuilder::held_at)
    /// - [`kind`](TaskHoldOutBuilder::kind)
    /// - [`reason`](TaskHoldOutBuilder::reason)
    pub fn build(self) -> Result<TaskHoldOut, BuildError> {
        Ok(TaskHoldOut {
            held_at: self.held_at.ok_or_else(|| BuildError::missing_field("held_at"))?,
            held_by: self.held_by,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
        })
    }
}
