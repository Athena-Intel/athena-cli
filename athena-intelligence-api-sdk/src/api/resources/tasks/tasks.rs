use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct TasksClient {
    pub http_client: HttpClient,
}

impl TasksClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// The tasks of a workspace the caller belongs to that they can open, soonest due first (tasks with no due date last, newest first). Open tasks unless status says otherwise. Filter by assignee (me for the caller's own), due dates (calendar days, inclusive), a label's name or a record the task links. A listed task carries no links and a null can_edit: read one task for them. Each says how it stands: who is working on it, whether it is held for a person, what it waits on and whether it is ready.
    ///
    /// # Arguments
    ///
    /// * `workspace_id` - The workspace to list; the caller must be a member.
    /// * `assignee_ref` - Only tasks assigned to this user_… or agent_asset_…, or me.
    /// * `status` - open (the default), done or all.
    /// * `due_on_or_before` - YYYY-MM-DD: only tasks due on or before this day.
    /// * `due_on_or_after` - YYYY-MM-DD: only tasks due on or after this day.
    /// * `label` - Only tasks with a label of this name, whatever its case.
    /// * `linked_id` - Only tasks that link this asset or ontology object id.
    /// * `limit` - At most this many tasks.
    /// * `worker` - Your own name for the worker that is calling (1 to 64 letters, digits, -, _ or .), for when several workers share one API key. A claim made with a name is that worker's: another worker of the same caller is refused the task while the claim is live, and only the same name renews it or gives it back. Left out, the call is the caller's own, as from the app. The name is yours to choose and grants nothing.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list(
        &self,
        request: &TasksListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TaskListOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/tasks",
                None,
                QueryBuilder::new()
                    .string("workspace_id", request.workspace_id.clone())
                    .serialize("assignee_ref", request.assignee_ref.clone())
                    .serialize("status", request.status.clone())
                    .serialize("due_on_or_before", request.due_on_or_before.clone())
                    .serialize("due_on_or_after", request.due_on_or_after.clone())
                    .serialize("label", request.label.clone())
                    .serialize("linked_id", request.linked_id.clone())
                    .int("limit", request.limit.clone())
                    .serialize("worker", request.worker.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Create a task (an assignable to-do) in a workspace the caller belongs to, with an optional due date and time, priority, assignee, labels, links to the records it is about and a folder or project to put it in. It is the caller's own unless assignee_ref names someone who can already open it (assigning never shares it), or is null or the word nobody, which leaves it for whoever claims it. Each link must be a record the caller can open, and a parent folder needs edit access.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create(
        &self,
        request: &CreateTaskRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<TaskOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "api/v0/tasks",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Take the next ready task of a queue as the caller's to work on now: the first open task of the workspace the caller can change that nobody is working on, that is not held for a person and that waits on no open task. The caller's own tasks come first, then tasks assigned to nobody, each soonest due first by day; a task assigned to someone else is never taken. Narrow the queue with labels (a task must carry all of them) and a folder or project. It answers the task it claimed, or nothing_ready with how the queue stands in numbers: no task that was passed over is named. A blank label or folder id is refused, never ignored. Open to a person's own key or token; a credential acting as an agent or an automation is refused.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn claim_next(
        &self,
        request: &ClaimNextTaskRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<ClaimNextTaskOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "api/v0/tasks/claim-next",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Create up to 15 tasks in one call, with which of them wait on which: each item is a new task's fields, an optional key (its own name in the plan) and needs (other items' keys, or tasks that already exist, by T-number or asset id). The plan is checked whole before anything is created: a bad field, a key used twice, a loop, a task in needs the caller cannot open, or anything creating one of the tasks alone would refuse, refuses the plan and names the item. Tasks are then created one at a time, each with what it waits on, and a plan cannot be undone as a whole: one that stops part way answers partly_created with the tasks that exist. Send an idempotency key (in the body, or as the Idempotency-Key header) so that a retry within 24 hours creates only what is missing and answers the same tasks.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create_plan(
        &self,
        request: &CreateTaskPlanRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<TaskPlanOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "api/v0/tasks/plans",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// One task the caller can open: its status, due date, priority, assignee, labels, the records it links (each read with the caller's own access: one they can't open shows its kind only), whether they may change it, and how it stands: who is working on it and until when, why it waits on a person, the tasks it waits on (those the caller can open, and how many they can't), what the work produced and the outside items it is linked to.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The task's asset id.
    /// * `worker` - Your own name for the worker that is calling (1 to 64 letters, digits, -, _ or .), for when several workers share one API key. A claim made with a name is that worker's: another worker of the same caller is refused the task while the claim is live, and only the same name renews it or gives it back. Left out, the call is the caller's own, as from the app. The name is yours to choose and grants nothing.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get(
        &self,
        asset_id: &str,
        request: &TasksGetQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TaskOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/tasks/{}", asset_id),
                None,
                QueryBuilder::new()
                    .serialize("worker", request.worker.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Change a task: a field left out is kept, and an explicit null clears it (title and status cannot be cleared). Needs edit access, and the task must not be in the trash. labels and links are replaced whole; links already on it that the caller cannot open are kept. add_labels and remove_labels name labels instead and are applied to the labels the task carries now, so two callers that each add one both keep theirs (never with labels in one change). Marking it done records who and when.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The task's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn update(
        &self,
        asset_id: &str,
        request: &UpdateTaskRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<TaskOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("api/v0/tasks/{}", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Say which tasks must be done before this one: the whole list, by asset id or by number (T-12). The task is not ready, and cannot be claimed, while one of them is still open. Each must be a task of the same workspace the caller can open, never the task itself and never one that already waits on it; at most 50. A task it already waits on that the caller cannot open stays. Needs edit access.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The task's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn set_blocked_by(
        &self,
        asset_id: &str,
        request: &SetTaskBlockedByRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<TaskOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("api/v0/tasks/{}/blocked-by", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Take a task as the caller's to work on now, for a lease (30 minutes unless lease_minutes says otherwise, from 1 minute to 24 hours), or renew a claim the caller already holds. Needs edit access. Refused while the task is done, held for a person, assigned to someone else, waiting on an open task, or claimed by someone else. With a worker's name the claim is that worker's: another worker of the same caller is refused it while it is live. A claim lapses when its lease runs out: renew it by claiming again while you work. Claiming grants nothing.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The task's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn claim(
        &self,
        asset_id: &str,
        request: &Option<ClaimTaskRequestIn>,
        options: Option<RequestOptions>,
    ) -> Result<TaskOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/tasks/{}/claim", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Give back a task the caller holds, so someone else can claim it. Only the caller's own claim is dropped: with a worker's name, the claim that worker made (or one made with no worker named). A task the caller does not hold is answered as it stands, with nothing changed.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The task's asset id.
    /// * `worker` - Your own name for the worker that is calling (1 to 64 letters, digits, -, _ or .), for when several workers share one API key. A claim made with a name is that worker's: another worker of the same caller is refused the task while the claim is live, and only the same name renews it or gives it back. Left out, the call is the caller's own, as from the app. The name is yours to choose and grants nothing.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn release_claim(
        &self,
        asset_id: &str,
        request: &ReleaseClaimQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<TaskOut, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("api/v0/tasks/{}/claim", asset_id),
                None,
                QueryBuilder::new()
                    .serialize("worker", request.worker.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Hold an open task for a person: say in one line what it waits for (a question, an approval, or that the work failed). A held task stays open but is not ready, and nobody can claim it until the hold is lifted; the tasks that wait on it keep waiting. Holding ends any claim on the task and tells its assignee and followers. Holding a task already held replaces its hold. Needs edit access. A credential acting as an agent or an automation holds only a task it holds the claim on, or that nobody does.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The task's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn hold(
        &self,
        asset_id: &str,
        request: &HoldTaskRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<TaskOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("api/v0/tasks/{}/hold", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Lift the hold on a task, so it is ready again (or waits on the tasks it still waits on). Needs edit access. A task that is not held is answered as it stands, with nothing changed.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The task's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn release_hold(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<TaskOut, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("api/v0/tasks/{}/hold", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Mark a task done (completed, or not_planned: won't do), or open it again. Needs edit access, and the task must not be in the trash. Marking it done records who, when and why, and with note what the work produced; it ends any claim and any hold on the task. Reopening clears them all, and the answer says who had completed the task, when, and the note the reopening cleared (already_done_by_ref, already_done_at, previous_completion_note). Marking done a task that is done already is not refused: who completed it and when stay, a reason or note sent replaces the one it had, and the answer says so (already_done, with who had completed it, when, and the note it had).
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The task's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn set_status(
        &self,
        asset_id: &str,
        request: &SetTaskStatusRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<TaskOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/tasks/{}/status", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
