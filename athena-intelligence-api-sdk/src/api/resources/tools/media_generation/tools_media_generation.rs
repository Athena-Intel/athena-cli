use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct MediaGenerationClient {
    pub http_client: HttpClient,
}

impl MediaGenerationClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Generates an image from a text prompt and saves it as an image asset in the workspace. Also edits images: pass existing image assets as reference_image_asset_ids to change or restyle an image, combine several images into one, or keep a person, product or style the same. Runs OpenAI GPT Image 2.5 (Flare) by default; GPT Image 2.5 Sunburst, GPT Image 2, GPT Image 1 and Google Nano Banana (Gemini image models) are selectable in the tool's settings when it is @-mentioned.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn generate_image(
        &self,
        request: &GenerateImageInput,
        options: Option<RequestOptions>,
    ) -> Result<serde_json::Value, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "api/v0/tools/media-generation/generate-image",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
