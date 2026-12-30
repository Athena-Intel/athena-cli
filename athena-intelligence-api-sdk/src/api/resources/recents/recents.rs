use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct RecentsClient {
    pub http_client: HttpClient,
}

impl RecentsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// The assets the signed-in person opened last in one workspace, in Athena or in an app that records opens, the latest first. Only their own opens, and only assets they can still open: one that was archived or is no longer shared with them is left out. Nobody can read another person's opens, and an API key can't read its owner's.
    ///
    /// # Arguments
    ///
    /// * `workspace_id` - The workspace whose assets to list. Left out, the one the person has selected in Athena.
    /// * `limit` - How many assets to return.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list(
        &self,
        request: &RecentsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<RecentsResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/me/recents",
                None,
                QueryBuilder::new()
                    .serialize("workspace_id", request.workspace_id.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Record that the signed-in person opened an asset, so it comes first in their recently opened list, here and in Athena. Call it when your app shows them the asset. Only they see that list; admins see a view of the asset in its activity log, as when it is opened in Athena. The asset itself doesn't change.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The asset the person opened.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn record(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<RecordOpenResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/me/recents/{}", asset_id),
                None,
                None,
                options,
            )
            .await
    }
}
