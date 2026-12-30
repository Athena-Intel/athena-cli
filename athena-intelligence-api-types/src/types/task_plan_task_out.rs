pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One item of a plan, as the plan left it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TaskPlanTaskOut {
    /// Whether this call created it. False: an earlier call with the same idempotency key did, or it was not created.
    #[serde(default)]
    pub created_now: bool,
    /// The asset id of the task it was created as; null when it was not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Its place in the plan as sent, from 1.
    #[serde(default)]
    pub item: i64,
    /// The key it was sent with, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The task, read as the caller (no links and a null can_edit, as in a list); null when it was not created, or was created by an earlier call and the caller can no longer open it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<TaskOut>,
}

impl TaskPlanTaskOut {
    pub fn builder() -> TaskPlanTaskOutBuilder {
        <TaskPlanTaskOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaskPlanTaskOutBuilder {
    created_now: Option<bool>,
    id: Option<String>,
    item: Option<i64>,
    key: Option<String>,
    task: Option<TaskOut>,
}

impl TaskPlanTaskOutBuilder {
    pub fn created_now(mut self, value: bool) -> Self {
        self.created_now = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn item(mut self, value: i64) -> Self {
        self.item = Some(value);
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn task(mut self, value: TaskOut) -> Self {
        self.task = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TaskPlanTaskOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_now`](TaskPlanTaskOutBuilder::created_now)
    /// - [`item`](TaskPlanTaskOutBuilder::item)
    pub fn build(self) -> Result<TaskPlanTaskOut, BuildError> {
        Ok(TaskPlanTaskOut {
            created_now: self.created_now.ok_or_else(|| BuildError::missing_field("created_now"))?,
            id: self.id,
            item: self.item.ok_or_else(|| BuildError::missing_field("item"))?,
            key: self.key,
            task: self.task,
        })
    }
}
