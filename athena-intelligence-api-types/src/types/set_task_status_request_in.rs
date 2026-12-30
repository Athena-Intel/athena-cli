pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SetTaskStatusRequestIn {
    /// What the work produced, in a few lines, with status done (at most 2,000 characters; the detail goes in a comment). Refused with status open; reopening the task clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// Why it is done, with status done: completed (when left out) or not_planned (won't do). Refused with status open. Also taken as completion_reason, the name PATCH and the task itself use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<SetTaskStatusRequestInReason>,
    /// open or done.
    pub status: SetTaskStatusRequestInStatus,
    /// Your own name for the worker that is calling (1 to 64 letters, digits, -, _ or .), for when several workers share one API key. A claim made with a name is that worker's: another worker of the same caller is refused the task while the claim is live, and only the same name renews it or gives it back. Left out, the call is the caller's own, as from the app. The name is yours to choose and grants nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worker: Option<String>,
}

impl SetTaskStatusRequestIn {
    pub fn builder() -> SetTaskStatusRequestInBuilder {
        <SetTaskStatusRequestInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetTaskStatusRequestInBuilder {
    note: Option<String>,
    reason: Option<SetTaskStatusRequestInReason>,
    status: Option<SetTaskStatusRequestInStatus>,
    worker: Option<String>,
}

impl SetTaskStatusRequestInBuilder {
    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    pub fn reason(mut self, value: SetTaskStatusRequestInReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn status(mut self, value: SetTaskStatusRequestInStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn worker(mut self, value: impl Into<String>) -> Self {
        self.worker = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SetTaskStatusRequestIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](SetTaskStatusRequestInBuilder::status)
    pub fn build(self) -> Result<SetTaskStatusRequestIn, BuildError> {
        Ok(SetTaskStatusRequestIn {
            note: self.note,
            reason: self.reason,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            worker: self.worker,
        })
    }
}

