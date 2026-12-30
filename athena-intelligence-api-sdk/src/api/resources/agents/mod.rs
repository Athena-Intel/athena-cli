use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub mod general;
pub use general::GeneralClient;
pub struct AgentsClient {
    pub http_client: HttpClient,
    pub general: GeneralClient,
}

impl AgentsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            general: GeneralClient::new(config.clone())?,
        })
    }

    /// The agents of one workspace the caller can open, the last changed first: each one's name, what it is for, who made it, whether it is published and whether the caller may edit it. How an agent works (its instructions, model and tools) is not part of it. Archived agents are never listed. To send one a message, `POST /api/v0/collab-agents/{asset_id}/messages`.
    ///
    /// # Arguments
    ///
    /// * `query` - Words to find in names and tags: every one must match.
    /// * `created_by` - Only agents these users made: user ids, or `me`.
    /// * `favorites_only` - Only the caller's own favorites.
    /// * `sort_by` - What to order by. `title` is the name; `relevance` puts the best match for `query` first, whichever the direction.
    /// * `sort_direction` - `desc`: the newest, or the last by name, first. `updated_at` takes no other.
    /// * `limit` - How many agents to return.
    /// * `cursor` - `next_cursor` of the page before, with the same filters.
    /// * `workspace_id` - The workspace whose agents to list; the caller must be a member. Left out, the one the person has selected in Athena.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list(
        &self,
        request: &AgentsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AgentListResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/agents",
                None,
                QueryBuilder::new()
                    .structured_query("query", request.query.clone())
                    .serialize("created_by", request.created_by.clone())
                    .bool("favorites_only", request.favorites_only.clone())
                    .serialize("sort_by", request.sort_by.clone())
                    .serialize("sort_direction", request.sort_direction.clone())
                    .int("limit", request.limit.clone())
                    .serialize("cursor", request.cursor.clone())
                    .serialize("workspace_id", request.workspace_id.clone())
                    .build(),
                options,
            )
            .await
    }
}
