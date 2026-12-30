use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct DashboardsClient {
    pub http_client: HttpClient,
}

impl DashboardsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Read a dashboard: how it is laid out and what is on it, never the numbers it draws. Without `state` you get what you would see in Athena: the draft of a published dashboard when you may see it, and otherwise what everybody sees.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The dashboard's asset id.
    /// * `state` - `draft`: the draft of a published dashboard; 404 with the code `no_draft` when there is none that you can see. `published`: what viewers see; 409 when the dashboard shows people each change as it is saved.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get(
        &self,
        asset_id: &str,
        request: &DashboardsGetQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<DashboardOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/dashboards/{}", asset_id),
                None,
                QueryBuilder::new()
                    .serialize("state", request.state.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Save a dashboard. A published dashboard's change goes to its draft, and viewers see it once a person publishes; any other's reaches everybody at once. Send the change with what it was made from: `read_state` and `read_definition`, as they were read. In a draft, what others changed beside it is kept, and a part they changed too refuses the save. Outside a draft, any change since refuses it. Every figure, semantic model and other asset the change adds must be one you can open. Needs edit access.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The dashboard's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn save(
        &self,
        asset_id: &str,
        request: &SaveDashboardIn,
        options: Option<RequestOptions>,
    ) -> Result<SavedDashboardOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("api/v0/dashboards/{}/definition", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Make the draft of a published dashboard what is published again. What it held is kept as a version first, so restoring that version undoes this. Nothing changes for viewers. Needs edit access.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The dashboard's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn discard_draft(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<RestoredDashboardOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/dashboards/{}/discard-draft", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Choose whether people see each change of a dashboard as it is saved (`in_place`) or what was last published (`publish`). Going to `in_place` is how a dashboard is unpublished: its draft, as it is now, reaches everybody who can view it. Its versions are kept either way. Tell the person what their viewers will see before you call it. Only a signed-in person who can edit the dashboard, or whom it is shared with at Can publish.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The dashboard's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn set_lifecycle(
        &self,
        asset_id: &str,
        request: &SetDashboardLifecycleIn,
        options: Option<RequestOptions>,
    ) -> Result<DashboardLifecycleOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("api/v0/dashboards/{}/lifecycle", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Publish a dashboard's draft: from now on everybody who views it sees this, and not each edit as it is saved. With `version_id`, publish an earlier version again instead. Only a signed-in person who can edit the dashboard, or whom it is shared with at Can publish: a key or an agent saves the draft, and never publishes it. The dashboard has to be in the `publish` lifecycle (`switch_to_draft_and_publish` otherwise). Where the workspace asks a second person, nothing is published (`publish_approval_required`), and the request is made in Athena.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The dashboard's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn publish(
        &self,
        asset_id: &str,
        request: &PublishDashboardIn,
        options: Option<RequestOptions>,
    ) -> Result<PublishedDashboardOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/dashboards/{}/publish", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// List the versions kept of a dashboard, newest first: the ones people saved or published, the ones kept by themselves, and when one was restored. While a dashboard is published, only for people who can see its draft: its viewers have no versions in Athena either.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The dashboard's asset id.
    /// * `include_autosaves` - Whether to list the ones kept by themselves.
    /// * `limit` - The most to list.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_versions(
        &self,
        asset_id: &str,
        request: &ListVersionsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<DashboardVersionsOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/dashboards/{}/versions", asset_id),
                None,
                QueryBuilder::new()
                    .bool("include_autosaves", request.include_autosaves.clone())
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Keep the dashboard as it is now as a version, with a name. Of a published dashboard, that is its draft. Nothing changes for viewers. Needs edit access.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The dashboard's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn save_version(
        &self,
        asset_id: &str,
        request: &SaveDashboardVersionIn,
        options: Option<RequestOptions>,
    ) -> Result<SavedDashboardVersionOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/dashboards/{}/versions", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Read a dashboard as it was in one of its versions, to look at it before restoring it. Answers the people `list_versions` answers.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The dashboard's asset id.
    /// * `version_id` - A version of the dashboard, from its list of versions.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_version(
        &self,
        asset_id: &str,
        version_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DashboardVersionDetailOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/dashboards/{}/versions/{}", asset_id, version_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Make a dashboard what it was in one of its versions. As it is now it is kept as a version first, so restoring that one undoes this. Of a published dashboard only the draft changes; any other changes for everybody at once. Every figure and semantic model the version adds must be one you can open. Needs edit access.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The dashboard's asset id.
    /// * `version_id` - A version of the dashboard, from its list of versions.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn restore_version(
        &self,
        asset_id: &str,
        version_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<RestoredDashboardOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v0/dashboards/{}/versions/{}/restore",
                    asset_id, version_id
                ),
                None,
                None,
                options,
            )
            .await
    }
}
