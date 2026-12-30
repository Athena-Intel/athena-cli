pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The task that was claimed, or how the queue stands when nothing is ready.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ClaimNextTaskOut {
    /// With nothing_ready: the same in numbers. No task is named.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub queue: Option<TaskQueueCountsOut>,
    /// With nothing_ready: how the queue stands, in one line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// claimed or nothing_ready.
    pub result: ClaimNextTaskOutResult,
    /// The task now claimed by the caller; null when nothing is ready.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<TaskOut>,
}

impl ClaimNextTaskOut {
    pub fn builder() -> ClaimNextTaskOutBuilder {
        <ClaimNextTaskOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ClaimNextTaskOutBuilder {
    queue: Option<TaskQueueCountsOut>,
    reason: Option<String>,
    result: Option<ClaimNextTaskOutResult>,
    task: Option<TaskOut>,
}

impl ClaimNextTaskOutBuilder {
    pub fn queue(mut self, value: TaskQueueCountsOut) -> Self {
        self.queue = Some(value);
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn result(mut self, value: ClaimNextTaskOutResult) -> Self {
        self.result = Some(value);
        self
    }

    pub fn task(mut self, value: TaskOut) -> Self {
        self.task = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ClaimNextTaskOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`result`](ClaimNextTaskOutBuilder::result)
    pub fn build(self) -> Result<ClaimNextTaskOut, BuildError> {
        Ok(ClaimNextTaskOut {
            queue: self.queue,
            reason: self.reason,
            result: self.result.ok_or_else(|| BuildError::missing_field("result"))?,
            task: self.task,
        })
    }
}
