use crate::api::*;
use crate::{ApiError, ByteStream, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub mod agent_identity;
pub use agent_identity::AgentIdentityClient;
pub mod asset_graph;
pub use asset_graph::AssetGraphClient;
pub mod calendar;
pub use calendar::CalendarClient;
pub mod email;
pub use email::EmailClient;
pub mod media_generation;
pub use media_generation::MediaGenerationClient;
pub mod olympus_drive;
pub use olympus_drive::OlympusDriveClient;
pub mod sheets;
pub use sheets::SheetsClient;
pub mod structured_data_extractor;
pub use structured_data_extractor::StructuredDataExtractorClient;
pub mod system_operations;
pub use system_operations::SystemOperationsClient;
pub mod tasks;
pub use tasks::TasksClient2;
pub struct ToolsClient {
    pub http_client: HttpClient,
    pub agent_identity: AgentIdentityClient,
    pub asset_graph: AssetGraphClient,
    pub calendar: CalendarClient,
    pub email: EmailClient,
    pub media_generation: MediaGenerationClient,
    pub olympus_drive: OlympusDriveClient,
    pub sheets: SheetsClient,
    pub structured_data_extractor: StructuredDataExtractorClient,
    pub system_operations: SystemOperationsClient,
    pub tasks: TasksClient2,
}

impl ToolsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
            agent_identity: AgentIdentityClient::new(config.clone())?,
            asset_graph: AssetGraphClient::new(config.clone())?,
            calendar: CalendarClient::new(config.clone())?,
            email: EmailClient::new(config.clone())?,
            media_generation: MediaGenerationClient::new(config.clone())?,
            olympus_drive: OlympusDriveClient::new(config.clone())?,
            sheets: SheetsClient::new(config.clone())?,
            structured_data_extractor: StructuredDataExtractorClient::new(config.clone())?,
            system_operations: SystemOperationsClient::new(config.clone())?,
            tasks: TasksClient2::new(config.clone())?,
        })
    }

    /// List tools with their argument schemas. Filter by toolkit, or to only those the caller can invoke over HTTP. Open to every workspace member; invoking most tools over HTTP is restricted to environment administrators, and invocable and refusal_reason say which ones this caller can invoke.
    ///
    /// # Arguments
    ///
    /// * `toolkit` - Only return tools in this toolkit (identifier or alias).
    /// * `invocable_only` - Only return tools the caller can currently invoke over HTTP.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_definitions(
        &self,
        request: &ListDefinitionsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ListToolsResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/tools",
                None,
                QueryBuilder::new()
                    .serialize("toolkit", request.toolkit.clone())
                    .bool("invocable_only", request.invocable_only.clone())
                    .build(),
                options,
            )
            .await
    }

    /// List the read_asset capabilities for every supported asset type: available output formats, the default format, accepted and preferred anchors, and the pagination protocol. Static metadata; no asset access required.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_asset_capabilities(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<AssetCapabilitiesResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/tools/asset/capabilities",
                None,
                None,
                options,
            )
            .await
    }

    /// Get the chunks of a file.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_asset_chunks(
        &self,
        request: &FileChunkRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<serde_json::Value, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "api/v0/tools/asset/chunks",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Get the content of an asset.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_asset_content(
        &self,
        request: &GetAssetContentQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AssetContentRequestOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/tools/asset/content",
                None,
                QueryBuilder::new()
                    .string("asset_id", request.asset_id.clone())
                    .bool("include_comments", request.include_comments.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Read one or more assets with citation-style anchors, output format selection (text/json/image), and pagination. Each result discloses the asset type's read capabilities and returns a structured teaching error when a read fails. Mirrors the agent's read_asset tool.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn read_asset(
        &self,
        request: &AssetReadRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<AssetReadResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "api/v0/tools/asset/read",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Get a screenshot of a specific page from an asset.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_asset_screenshot(
        &self,
        request: &GetAssetScreenshotQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AssetScreenshotResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/tools/asset/screenshot",
                None,
                QueryBuilder::new()
                    .string("asset_id", request.asset_id.clone())
                    .int("page_number", request.page_number.clone())
                    .build(),
                options,
            )
            .await
    }

    /// List contents of an asset (Folder, Collection, Project) or entire workspace in a tree structure.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_contents(
        &self,
        request: &ListContentsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<FolderResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/tools/contents",
                None,
                QueryBuilder::new()
                    .serialize("asset_id", request.asset_id.clone())
                    .bool(
                        "include_asset_details",
                        request.include_asset_details.clone(),
                    )
                    .bool("include_system_files", request.include_system_files.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Read a tabular asset as a JSON data frame.
    ///
    /// Returns `columns`, an optional `index`, and `data` rows (pandas "split"
    /// orientation) for an asset the caller can read: an Athena spreadsheet, a
    /// file-backed live spreadsheet (SharePoint, OneDrive, Drive, iManage), or an
    /// uploaded CSV, TSV, Excel or Parquet file. `row_limit` caps the rows
    /// returned, `columns` selects columns by name or position, `sheet_name` picks
    /// the sheet of an Excel file (the first by default), and `separator` sets the
    /// delimiter of a CSV file (a TSV file is always read tab-separated). A CSV or
    /// TSV whose rows have different numbers of fields, such as a multi-section
    /// export, is read whole: every row is padded with empty cells to the widest
    /// row, and the first row is the header. Any other asset type is a 415; a file
    /// the parser cannot read is a 500 carrying the parser's message.
    ///
    /// # Arguments
    ///
    /// * `columns` - should be a list of strings or a list of integers
    /// * `sheet_name` - only for excel files
    /// * `separator` - only for csv files
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn data_frame(
        &self,
        request: &DataFrameQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<DataFrameRequestOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/tools/file/data-frame",
                None,
                QueryBuilder::new()
                    .string("asset_id", request.asset_id.clone())
                    .serialize("row_limit", request.row_limit.clone())
                    .serialize("index_column", request.index_column.clone())
                    .serialize("columns", request.columns.clone())
                    .serialize("sheet_name", request.sheet_name.clone())
                    .serialize("separator", request.separator.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Stream an asset's raw file data. Prefer GET /api/v0/assets/{asset_id}/download for downloads: it converts native collaborative assets to their canonical Office format (documents to .docx, spreadsheets to .xlsx, presentations to .pptx), prefers original over converted bytes, sets a Content-Disposition filename, and fails with an HTTP error instead of degrading to a text summary of the asset.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Streaming file download (use .into_bytes() to collect or stream chunks)
    pub async fn raw_data(
        &self,
        request: &RawDataQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ByteStream, ApiError> {
        self.http_client
            .execute_stream_request(
                Method::GET,
                "api/v0/tools/file/raw-data",
                None,
                QueryBuilder::new()
                    .string("asset_id", request.asset_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Save a file as an asset in the target workspace. Send the file as the multipart form field `file`. `parent_folder_id` and `workspace_id` are optional and may be sent either as query parameters or as multipart form fields next to `file`; sent both ways, the two values must match (a 400 otherwise). The asset is saved into `workspace_id` (default: the caller's current workspace) and filed into `parent_folder_id` (default: the caller's default folder), which must be a folder in that workspace the caller can edit. A file made from another asset (a video from a film) can name it in `exported_from_asset_id`, sent either way too: the new asset is linked to the one it came from. An agent's run that made the same file again sends `in_place_of` with it, the file it exported before, which then gets a new version instead of a new asset beside it. A graphic's file (.vectorcraft) makes no graphic yet: sent by a caller who may create graphics it is refused (422) and not stored, and sent by anyone else it is saved as the file it is. To save over an existing graphic that has a saved file instead of creating an asset, send `asset_id` (and `based_on_sha256`, the save the file was changed from), as query parameters or form fields.
    ///
    /// # Arguments
    ///
    /// * `parent_folder_id` - Identifier of the folder into which the asset should be saved
    /// * `workspace_id` - Identifier of the workspace to save the asset into. Defaults to the caller's current workspace. The caller must be a member of the specified workspace.
    /// * `asset_id` - Save over an existing graphic instead of creating an asset: the identifier of a graphic the caller can edit. The file must be a graphic's file (.vectorcraft) and becomes the graphic's current save. Only an agent's run acting for a person saves over one; any other caller is refused (403). Only a graphic that already has a saved file takes one; any other is refused (409). Cannot be combined with `parent_folder_id`. Sent with `workspace_id`, the graphic must be in that workspace (a 400 otherwise). Any other asset type is refused (404).
    /// * `based_on_sha256` - Only with `asset_id`: the lowercase hex SHA-256 of the graphic's save the file was changed from (the file its download answered). When it is not the graphic's current save, or is left out, nothing is written and the request is refused (409).
    /// * `exported_from_asset_id` - Identifier of the asset the file was made from (the film a video was exported from, the audio mix a sound was). The saved file is linked to it, so each shows in the other's lineage. The caller must be able to open it; the link gives nobody access to it.
    /// * `in_place_of` - Identifier of a file that was exported from `exported_from_asset_id` before. The file sent becomes its next version instead of a new asset: its address, name, folder and sharing stay, and what it was stays in its version history. Only an agent's run acting for a person may send it; every other caller is refused (403). The person needs edit access to both.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn save_asset(
        &self,
        request: &SaveAssetRequest,
        options: Option<RequestOptions>,
    ) -> Result<SaveAssetRequestOut, ApiError> {
        self.http_client
            .execute_multipart_request(
                Method::POST,
                "api/v0/tools/file/save",
                request.clone().to_multipart(),
                QueryBuilder::new()
                    .serialize("parent_folder_id", request.parent_folder_id.clone())
                    .serialize("workspace_id", request.workspace_id.clone())
                    .serialize("asset_id", request.asset_id.clone())
                    .serialize("based_on_sha256", request.based_on_sha256.clone())
                    .serialize(
                        "exported_from_asset_id",
                        request.exported_from_asset_id.clone(),
                    )
                    .serialize("in_place_of", request.in_place_of.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Get one tool's definition and argument schema. Open to every workspace member; a tool the caller cannot see answers 404.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_definition(
        &self,
        tool_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ToolDefinitionOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/tools/{}", tool_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Invoke a tool synchronously and return its result. Restricted to environment administrators, except for the tools the listing reports as invocable for the caller. Policy refusals (unknown tool, not permitted, needs approval, wrong surface) are HTTP errors; a tool that runs and fails returns 200 with success=false.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn invoke(
        &self,
        tool_id: &str,
        request: &InvokeToolRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<InvokeToolResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/tools/{}/invoke", tool_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
