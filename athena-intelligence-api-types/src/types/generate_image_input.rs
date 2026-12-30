pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GenerateImageInput {
    /// Optional filename for the generated image (e.g., 'my_image.png').
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// The text prompt to generate an image from. Be descriptive and detailed for best results.
    #[serde(default)]
    pub prompt: String,
    /// Optional asset ids of existing image assets to work from, at most 8. Pass them to edit an image (change, extend or restyle it), to combine several images into one, or to keep a person, product or style the same; the prompt then says what to make from them. Use the ids of images in the conversation (an attached or mentioned image's asset_... id, or the asset_id an earlier generate_image call returned). PNG, JPEG and WebP images only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_image_asset_ids: Option<Vec<String>>,
}

impl GenerateImageInput {
    pub fn builder() -> GenerateImageInputBuilder {
        <GenerateImageInputBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GenerateImageInputBuilder {
    file_name: Option<String>,
    prompt: Option<String>,
    reference_image_asset_ids: Option<Vec<String>>,
}

impl GenerateImageInputBuilder {
    pub fn file_name(mut self, value: impl Into<String>) -> Self {
        self.file_name = Some(value.into());
        self
    }

    pub fn prompt(mut self, value: impl Into<String>) -> Self {
        self.prompt = Some(value.into());
        self
    }

    pub fn reference_image_asset_ids(mut self, value: Vec<String>) -> Self {
        self.reference_image_asset_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GenerateImageInput`].
    /// This method will fail if any of the following fields are not set:
    /// - [`prompt`](GenerateImageInputBuilder::prompt)
    pub fn build(self) -> Result<GenerateImageInput, BuildError> {
        Ok(GenerateImageInput {
            file_name: self.file_name,
            prompt: self.prompt.ok_or_else(|| BuildError::missing_field("prompt"))?,
            reference_image_asset_ids: self.reference_image_asset_ids,
        })
    }
}

