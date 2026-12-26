pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// What a plan created: every item in the order sent.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TaskPlanOut {
    /// How many of the plan's tasks exist.
    #[serde(default)]
    pub count: i64,
    /// How many of them this call created.
    #[serde(default)]
    pub created_now: i64,
    /// created: every task of the plan exists. partly_created: the plan stopped part way, and nothing it created was undone.
    pub result: TaskPlanOutResult,
    /// With partly_created: which item was not created, why, and how to finish the plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stopped: Option<String>,
    /// Every item, in the order sent.
    #[serde(default)]
    pub tasks: Vec<TaskPlanTaskOut>,
}

impl TaskPlanOut {
    pub fn builder() -> TaskPlanOutBuilder {
        <TaskPlanOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaskPlanOutBuilder {
    count: Option<i64>,
    created_now: Option<i64>,
    result: Option<TaskPlanOutResult>,
    stopped: Option<String>,
    tasks: Option<Vec<TaskPlanTaskOut>>,
}

impl TaskPlanOutBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn created_now(mut self, value: i64) -> Self {
        self.created_now = Some(value);
        self
    }

    pub fn result(mut self, value: TaskPlanOutResult) -> Self {
        self.result = Some(value);
        self
    }

    pub fn stopped(mut self, value: impl Into<String>) -> Self {
        self.stopped = Some(value.into());
        self
    }

    pub fn tasks(mut self, value: Vec<TaskPlanTaskOut>) -> Self {
        self.tasks = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TaskPlanOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](TaskPlanOutBuilder::count)
    /// - [`created_now`](TaskPlanOutBuilder::created_now)
    /// - [`result`](TaskPlanOutBuilder::result)
    /// - [`tasks`](TaskPlanOutBuilder::tasks)
    pub fn build(self) -> Result<TaskPlanOut, BuildError> {
        Ok(TaskPlanOut {
            count: self.count.ok_or_else(|| BuildError::missing_field("count"))?,
            created_now: self.created_now.ok_or_else(|| BuildError::missing_field("created_now"))?,
            result: self.result.ok_or_else(|| BuildError::missing_field("result"))?,
            stopped: self.stopped,
            tasks: self.tasks.ok_or_else(|| BuildError::missing_field("tasks"))?,
        })
    }
}
