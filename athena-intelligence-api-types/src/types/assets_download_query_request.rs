pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for download
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AssetsDownloadQueryRequest {
    /// Office live sync: when true and the asset is an Athena spreadsheet, a PPTX Studio presentation or a Word document, the downloaded .xlsx / .pptx / .docx carries the Athena for Office add-in's link record and opens already syncing with this asset; a Word document's requires EDIT access. Ignored for every other asset type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live_sync: Option<bool>,
    /// Read-only copy: when true and the asset is a Word document, the downloaded .docx carries no live-sync link and Word's Read-only recommended setting, so Word offers to open it read-only. Cannot be combined with `live_sync`. Ignored for every other asset type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_only: Option<bool>,
    /// GUID of the installed add-in manifest the live-sync record should reference (defaults to this deployment's Athena add-in). Only read together with `live_sync`; use it to target a preview-channel sideload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addin_id: Option<String>,
    /// `pdf` downloads a Notepad as a PDF of the page as it reads now instead of a .docx. A 400 for every other asset type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_type: Option<DownloadAssetsRequestOutputType>,
    /// The PDF's paper, upright, with one-inch margins. Only read together with `output_type=pdf`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paper_size: Option<DownloadAssetsRequestPaperSize>,
    /// The size of what is on the PDF's pages, in percent: below 100 fits more on a page. The paper and its margins stay as they are. Only read together with `output_type=pdf`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scale: Option<i64>,
}

impl AssetsDownloadQueryRequest {
    pub fn builder() -> AssetsDownloadQueryRequestBuilder {
        <AssetsDownloadQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AssetsDownloadQueryRequestBuilder {
    live_sync: Option<bool>,
    read_only: Option<bool>,
    addin_id: Option<String>,
    output_type: Option<DownloadAssetsRequestOutputType>,
    paper_size: Option<DownloadAssetsRequestPaperSize>,
    scale: Option<i64>,
}

impl AssetsDownloadQueryRequestBuilder {
    pub fn live_sync(mut self, value: bool) -> Self {
        self.live_sync = Some(value);
        self
    }

    pub fn read_only(mut self, value: bool) -> Self {
        self.read_only = Some(value);
        self
    }

    pub fn addin_id(mut self, value: impl Into<String>) -> Self {
        self.addin_id = Some(value.into());
        self
    }

    pub fn output_type(mut self, value: DownloadAssetsRequestOutputType) -> Self {
        self.output_type = Some(value);
        self
    }

    pub fn paper_size(mut self, value: DownloadAssetsRequestPaperSize) -> Self {
        self.paper_size = Some(value);
        self
    }

    pub fn scale(mut self, value: i64) -> Self {
        self.scale = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AssetsDownloadQueryRequest`].
    pub fn build(self) -> Result<AssetsDownloadQueryRequest, BuildError> {
        Ok(AssetsDownloadQueryRequest {
            live_sync: self.live_sync,
            read_only: self.read_only,
            addin_id: self.addin_id,
            output_type: self.output_type,
            paper_size: self.paper_size,
            scale: self.scale,
        })
    }
}

