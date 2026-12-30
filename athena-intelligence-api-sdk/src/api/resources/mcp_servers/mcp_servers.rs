use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct McpServersClient {
    pub http_client: HttpClient,
}

impl McpServersClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// The MCP servers Athena offers one workspace, and whether the caller has signed in to each. How a server is reached is never part of it. Servers an agent or a person added themselves are not listed.
    ///
    /// # Arguments
    ///
    /// * `workspace_id` - The workspace whose servers to list; the caller must be a member.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list(
        &self,
        request: &McpServersListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<McpServerListResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/mcp-servers",
                None,
                QueryBuilder::new()
                    .string("workspace_id", request.workspace_id.clone())
                    .build(),
                options,
            )
            .await
    }
}
