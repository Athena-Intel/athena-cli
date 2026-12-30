pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ClaimNextTaskRequestIn {
    /// Only tasks placed directly in this folder, or linked by this project: one the caller can open. Left out or null: every task of the workspace the caller can open. A blank id is refused (400), never ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_id: Option<String>,
    /// Only tasks that carry every one of these label names, each matched whatever its case (at most 20: a task carries no more). Left out, null or an empty list: whatever their labels. A blank name is refused (400), never ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    /// How long the claim holds, in minutes (30 when left out).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lease_minutes: Option<i64>,
    /// Your own name for the worker that is calling (1 to 64 letters, digits, -, _ or .), for when several workers share one API key. A claim made with a name is that worker's: another worker of the same caller is refused the task while the claim is live, and only the same name renews it or gives it back. Left out, the call is the caller's own, as from the app. The name is yours to choose and grants nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worker: Option<String>,
    /// The workspace whose tasks to take from; the caller is a member.
    #[serde(default)]
    pub workspace_id: String,
}

impl ClaimNextTaskRequestIn {
    pub fn builder() -> ClaimNextTaskRequestInBuilder {
        <ClaimNextTaskRequestInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ClaimNextTaskRequestInBuilder {
    folder_id: Option<String>,
    labels: Option<Vec<String>>,
    lease_minutes: Option<i64>,
    worker: Option<String>,
    workspace_id: Option<String>,
}

impl ClaimNextTaskRequestInBuilder {
    pub fn folder_id(mut self, value: impl Into<String>) -> Self {
        self.folder_id = Some(value.into());
        self
    }

    pub fn labels(mut self, value: Vec<String>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn lease_minutes(mut self, value: i64) -> Self {
        self.lease_minutes = Some(value);
        self
    }

    pub fn worker(mut self, value: impl Into<String>) -> Self {
        self.worker = Some(value.into());
        self
    }

    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ClaimNextTaskRequestIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`workspace_id`](ClaimNextTaskRequestInBuilder::workspace_id)
    pub fn build(self) -> Result<ClaimNextTaskRequestIn, BuildError> {
        Ok(ClaimNextTaskRequestIn {
            folder_id: self.folder_id,
            labels: self.labels,
            lease_minutes: self.lease_minutes,
            worker: self.worker,
            workspace_id: self.workspace_id.ok_or_else(|| BuildError::missing_field("workspace_id"))?,
        })
    }
}

