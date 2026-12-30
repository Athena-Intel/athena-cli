pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateTaskPlanRequestIn {
    /// Your own name for this plan (1 to 64 letters, digits, - or _), also taken as the Idempotency-Key header. Sending the same key and the same tasks again within 24 hours creates nothing twice and answers the same tasks, so always send one and reuse it when a call fails or stops part way.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub idempotency_key: Option<String>,
    /// A folder or project to put every task of the plan in; needs edit access there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_folder_id: Option<String>,
    /// The tasks to create, 1 to 15. Give each one another needs a key, and say what each waits on in needs.
    #[serde(default)]
    pub tasks: Vec<TaskPlanItemIn>,
    /// The workspace to create them in; the caller must be a member.
    #[serde(default)]
    pub workspace_id: String,
}

impl CreateTaskPlanRequestIn {
    pub fn builder() -> CreateTaskPlanRequestInBuilder {
        <CreateTaskPlanRequestInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateTaskPlanRequestInBuilder {
    idempotency_key: Option<String>,
    parent_folder_id: Option<String>,
    tasks: Option<Vec<TaskPlanItemIn>>,
    workspace_id: Option<String>,
}

impl CreateTaskPlanRequestInBuilder {
    pub fn idempotency_key(mut self, value: impl Into<String>) -> Self {
        self.idempotency_key = Some(value.into());
        self
    }

    pub fn parent_folder_id(mut self, value: impl Into<String>) -> Self {
        self.parent_folder_id = Some(value.into());
        self
    }

    pub fn tasks(mut self, value: Vec<TaskPlanItemIn>) -> Self {
        self.tasks = Some(value);
        self
    }

    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateTaskPlanRequestIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`tasks`](CreateTaskPlanRequestInBuilder::tasks)
    /// - [`workspace_id`](CreateTaskPlanRequestInBuilder::workspace_id)
    pub fn build(self) -> Result<CreateTaskPlanRequestIn, BuildError> {
        Ok(CreateTaskPlanRequestIn {
            idempotency_key: self.idempotency_key,
            parent_folder_id: self.parent_folder_id,
            tasks: self.tasks.ok_or_else(|| BuildError::missing_field("tasks"))?,
            workspace_id: self.workspace_id.ok_or_else(|| BuildError::missing_field("workspace_id"))?,
        })
    }
}

