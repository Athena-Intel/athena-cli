pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One task of a plan: a new task's fields, a key and what it waits on.
/// 
/// A field this model does not name is refused, so a misspelt ``needs`` never
/// creates a task that waits on nothing.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TaskPlanItemIn {
    /// Who it is for: user_… for a person, agent_asset_… for an agent, or me. Left out, the task is the caller's own; null or the word nobody, nobody's, for whoever claims it. The assignee must already be able to open it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assignee_ref: Option<String>,
    /// Details, in markdown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// YYYY-MM-DD: a calendar day, with no time zone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    /// HH:MM on a 24-hour clock; needs due_date and due_time_zone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_time: Option<String>,
    /// The IANA time zone of due_time, such as America/New_York.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub due_time_zone: Option<String>,
    /// Your own short name for this task, unique in the plan (lowercase letters, digits, - or _), so other items can name it in needs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// Label names (a plan's labels carry no color).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub labels: Option<Vec<String>>,
    /// What must be done before this task can start: other items' keys, or tasks that already exist (T-12 or an asset id). Left out: it is ready at once.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub needs: Option<Vec<String>>,
    /// A task to make it a sub-task of: one of the same workspace the caller can open and change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_task_id: Option<String>,
    /// How much it matters; left out, none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<TaskPlanItemInPriority>,
    /// What to do, in a short line (at most 500 characters).
    #[serde(default)]
    pub title: String,
}

impl TaskPlanItemIn {
    pub fn builder() -> TaskPlanItemInBuilder {
        <TaskPlanItemInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TaskPlanItemInBuilder {
    assignee_ref: Option<String>,
    description: Option<String>,
    due_date: Option<String>,
    due_time: Option<String>,
    due_time_zone: Option<String>,
    key: Option<String>,
    labels: Option<Vec<String>>,
    needs: Option<Vec<String>>,
    parent_task_id: Option<String>,
    priority: Option<TaskPlanItemInPriority>,
    title: Option<String>,
}

impl TaskPlanItemInBuilder {
    pub fn assignee_ref(mut self, value: impl Into<String>) -> Self {
        self.assignee_ref = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn due_date(mut self, value: impl Into<String>) -> Self {
        self.due_date = Some(value.into());
        self
    }

    pub fn due_time(mut self, value: impl Into<String>) -> Self {
        self.due_time = Some(value.into());
        self
    }

    pub fn due_time_zone(mut self, value: impl Into<String>) -> Self {
        self.due_time_zone = Some(value.into());
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn labels(mut self, value: Vec<String>) -> Self {
        self.labels = Some(value);
        self
    }

    pub fn needs(mut self, value: Vec<String>) -> Self {
        self.needs = Some(value);
        self
    }

    pub fn parent_task_id(mut self, value: impl Into<String>) -> Self {
        self.parent_task_id = Some(value.into());
        self
    }

    pub fn priority(mut self, value: TaskPlanItemInPriority) -> Self {
        self.priority = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TaskPlanItemIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`title`](TaskPlanItemInBuilder::title)
    pub fn build(self) -> Result<TaskPlanItemIn, BuildError> {
        Ok(TaskPlanItemIn {
            assignee_ref: self.assignee_ref,
            description: self.description,
            due_date: self.due_date,
            due_time: self.due_time,
            due_time_zone: self.due_time_zone,
            key: self.key,
            labels: self.labels,
            needs: self.needs,
            parent_task_id: self.parent_task_id,
            priority: self.priority,
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
