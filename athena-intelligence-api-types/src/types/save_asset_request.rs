pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SaveAssetRequest {
    #[serde(default)]
    #[serde(with = "crate::core::base64_bytes")]
    pub file: Vec<u8>,
    #[serde(skip)]
    pub parent_folder_id: Option<String>,
    #[serde(skip)]
    pub workspace_id: Option<String>,
    #[serde(skip)]
    pub asset_id: Option<String>,
    #[serde(skip)]
    pub based_on_sha256: Option<String>,
    #[serde(skip)]
    pub exported_from_asset_id: Option<String>,
    #[serde(skip)]
    pub in_place_of: Option<String>,
}
impl SaveAssetRequest {
    pub fn to_multipart(self) -> reqwest::multipart::Form {
    let mut form = reqwest::multipart::Form::new();

    form = form.part(
        "file",
        reqwest::multipart::Part::bytes(self.file.clone())
            .file_name("file")
            .mime_str("application/octet-stream").unwrap()
    );

    form
}
}

impl SaveAssetRequest {
    pub fn builder() -> SaveAssetRequestBuilder {
        <SaveAssetRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SaveAssetRequestBuilder {
    file: Option<Vec<u8>>,
    parent_folder_id: Option<String>,
    workspace_id: Option<String>,
    asset_id: Option<String>,
    based_on_sha256: Option<String>,
    exported_from_asset_id: Option<String>,
    in_place_of: Option<String>,
}

impl SaveAssetRequestBuilder {
    pub fn file(mut self, value: Vec<u8>) -> Self {
        self.file = Some(value);
        self
    }

    pub fn parent_folder_id(mut self, value: impl Into<String>) -> Self {
        self.parent_folder_id = Some(value.into());
        self
    }

    pub fn workspace_id(mut self, value: impl Into<String>) -> Self {
        self.workspace_id = Some(value.into());
        self
    }

    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn based_on_sha256(mut self, value: impl Into<String>) -> Self {
        self.based_on_sha256 = Some(value.into());
        self
    }

    pub fn exported_from_asset_id(mut self, value: impl Into<String>) -> Self {
        self.exported_from_asset_id = Some(value.into());
        self
    }

    pub fn in_place_of(mut self, value: impl Into<String>) -> Self {
        self.in_place_of = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SaveAssetRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`file`](SaveAssetRequestBuilder::file)
    pub fn build(self) -> Result<SaveAssetRequest, BuildError> {
        Ok(SaveAssetRequest {
            file: self.file.ok_or_else(|| BuildError::missing_field("file"))?,
            parent_folder_id: self.parent_folder_id,
            workspace_id: self.workspace_id,
            asset_id: self.asset_id,
            based_on_sha256: self.based_on_sha256,
            exported_from_asset_id: self.exported_from_asset_id,
            in_place_of: self.in_place_of,
        })
    }
}
