pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// How a queue's open tasks stand, in numbers: each task is counted once.
/// 
/// Only tasks the caller can open are counted, and none is named.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TaskQueueCountsOut {
    /// How many are assigned to someone other than the caller.
    #[serde(default)]
    pub assigned_to_someone_else: i64,
    /// Of those, how many someone is working on.
    #[serde(default)]
    pub claimed: i64,
    /// How many are held for a person.
    #[serde(default)]
    pub held: i64,
    /// Whether the queue holds more open tasks than one call reads (200): a ready one may be among them, so narrow the queue.
    #[serde(default)]
    pub more_may_match: bool,
    /// The open tasks of the queue the caller can open.
    #[serde(default)]
    pub open_tasks: i64,
    /// How many wait on a task that is still open.
    #[serde(default)]
    pub waiting_on_another_task: i64,
}

impl TaskQueueCountsOut {
    pub fn builder() -> TaskQueueCountsOutBuilder {
        <TaskQueueCountsOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaskQueueCountsOutBuilder {
    assigned_to_someone_else: Option<i64>,
    claimed: Option<i64>,
    held: Option<i64>,
    more_may_match: Option<bool>,
    open_tasks: Option<i64>,
    waiting_on_another_task: Option<i64>,
}

impl TaskQueueCountsOutBuilder {
    pub fn assigned_to_someone_else(mut self, value: i64) -> Self {
        self.assigned_to_someone_else = Some(value);
        self
    }

    pub fn claimed(mut self, value: i64) -> Self {
        self.claimed = Some(value);
        self
    }

    pub fn held(mut self, value: i64) -> Self {
        self.held = Some(value);
        self
    }

    pub fn more_may_match(mut self, value: bool) -> Self {
        self.more_may_match = Some(value);
        self
    }

    pub fn open_tasks(mut self, value: i64) -> Self {
        self.open_tasks = Some(value);
        self
    }

    pub fn waiting_on_another_task(mut self, value: i64) -> Self {
        self.waiting_on_another_task = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TaskQueueCountsOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`assigned_to_someone_else`](TaskQueueCountsOutBuilder::assigned_to_someone_else)
    /// - [`claimed`](TaskQueueCountsOutBuilder::claimed)
    /// - [`held`](TaskQueueCountsOutBuilder::held)
    /// - [`more_may_match`](TaskQueueCountsOutBuilder::more_may_match)
    /// - [`open_tasks`](TaskQueueCountsOutBuilder::open_tasks)
    /// - [`waiting_on_another_task`](TaskQueueCountsOutBuilder::waiting_on_another_task)
    pub fn build(self) -> Result<TaskQueueCountsOut, BuildError> {
        Ok(TaskQueueCountsOut {
            assigned_to_someone_else: self.assigned_to_someone_else.ok_or_else(|| BuildError::missing_field("assigned_to_someone_else"))?,
            claimed: self.claimed.ok_or_else(|| BuildError::missing_field("claimed"))?,
            held: self.held.ok_or_else(|| BuildError::missing_field("held"))?,
            more_may_match: self.more_may_match.ok_or_else(|| BuildError::missing_field("more_may_match"))?,
            open_tasks: self.open_tasks.ok_or_else(|| BuildError::missing_field("open_tasks"))?,
            waiting_on_another_task: self.waiting_on_another_task.ok_or_else(|| BuildError::missing_field("waiting_on_another_task"))?,
        })
    }
}
