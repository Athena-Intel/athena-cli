use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct UsersClient {
    pub http_client: HttpClient,
}

impl UsersClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Returns basic information about the authenticated user including name, email, workspace details, and all workspaces the user has access to.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn me(&self, options: Option<RequestOptions>) -> Result<UserInfoOut, ApiError> {
        self.http_client
            .execute_request(Method::GET, "api/v0/me", None, None, options)
            .await
    }

    /// The small settings the caller has kept in one app built on Athena (an application, an app on a computer, a user interface): every key they set there, with its value and when they set it. An app they have set nothing in answers an empty object. The settings are those of the user the credential signs in, never one the request names: no request can name another person. The app is whichever the path names among the apps that person may open; the credential does not say which app is calling. Not a place for secrets: never store a password, a token or a key here. A value is not sealed at rest and is returned as stored to any client signed in as the person.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The app's asset id: an application, a computer or a user interface.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn me_app_preferences(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<AppPreferencesResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/me/app-preferences/{}", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Set and remove the caller's small settings in one app built on Athena, and answer what they hold there after the write. The request is applied whole or not at all. The last writer wins per key by changed_at (never later than the server's clock): a key whose stored change is the same or newer is left as it is, which is not an error. A removed key is gone, so setting it again later stores it whatever its changed_at. Limits: A key is 1 to 64 characters: a lowercase letter or digit first, then lowercase letters, digits, dots, underscores or hyphens. A value is JSON of at most 4096 bytes serialized; at most 32 keys in one request and 64 per person in one app after it. The settings are those of the user the credential signs in, never one the request names: no request can name another person. The app is whichever the path names among the apps that person may open; the credential does not say which app is calling. Not a place for secrets: never store a password, a token or a key here. A value is not sealed at rest and is returned as stored to any client signed in as the person.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The app's asset id: an application, a computer or a user interface.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn set_me_app_preferences(
        &self,
        asset_id: &str,
        request: &SetAppPreferencesRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<AppPreferencesResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("api/v0/me/app-preferences/{}", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// The caller's email preferences for agent-sent mail in their current workspace: the domains and specific addresses they have approved as recipients, plus their custom drafting instruction. Built for computer-asset apps that compose or send email on the user's behalf, so they apply the same recipient policy the chat email tools enforce — a recipient is approved when its full address is in `approved_emails` or its domain is in `approved_domains` (both compared case-insensitively). Read-only: the policy is edited from Settings → Email & Meetings (`manage_url`).
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn me_email_preferences(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<MeEmailPreferencesResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/me/email-preferences",
                None,
                None,
                options,
            )
            .await
    }

    /// Counts of the caller's connected Microsoft 365 sources (mail, files, sites, chats) plus live SharePoint provisioning progress. Built for computer-asset apps to render a 'setting up your sources' state right after a viewer's first sign-in, while the background fan-outs are still filling in SharePoint and Teams.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn me_sources(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<MeSourcesResponseOut, ApiError> {
        self.http_client
            .execute_request(Method::GET, "api/v0/me/sources", None, None, options)
            .await
    }

    /// List the SSH public keys registered on the caller's Athena account. A registered key authenticates `ssh <computer_asset_id>@<gateway>` to every computer the caller can edit; keys are not tied to a workspace.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_ssh_keys(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<SshKeyListResponseOut, ApiError> {
        self.http_client
            .execute_request(Method::GET, "api/v0/me/ssh-keys", None, None, options)
            .await
    }

    /// Register an SSH public key (the contents of an OpenSSH `.pub` file) on the caller's account. Returns 400 for a malformed or unsupported key, 409 when the key is already registered or the caller has reached the per-account limit.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn add_ssh_key(
        &self,
        request: &AddSshKeyRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<SshKeyOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "api/v0/me/ssh-keys",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Delete an SSH public key from the caller's account. SSH sessions authenticated with the key are closed by the gateway within a minute. Returns 404 for a key the caller does not own.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn delete_ssh_key(
        &self,
        key_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<DeleteSshKeyResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("api/v0/me/ssh-keys/{}", key_id),
                None,
                None,
                options,
            )
            .await
    }
}
