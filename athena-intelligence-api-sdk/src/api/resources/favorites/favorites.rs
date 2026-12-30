use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct FavoritesClient {
    pub http_client: HttpClient,
}

impl FavoritesClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Make an asset the caller can open one of their favorites, here and in Athena. Only they see the mark, and the asset itself doesn't change. Adding one that already is a favorite changes nothing.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The asset's id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn add(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<FavoriteResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("api/v0/me/favorites/{}", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Take an asset out of the caller's favorites, here and in Athena. Only their own mark comes off. It works for an asset that is no longer shared with them, and changes nothing for one that is not a favorite.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The asset's id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn remove(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<FavoriteResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("api/v0/me/favorites/{}", asset_id),
                None,
                None,
                options,
            )
            .await
    }
}
