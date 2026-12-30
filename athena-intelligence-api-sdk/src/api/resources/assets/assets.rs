use crate::api::*;
use crate::{ApiError, ByteStream, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct AssetsClient {
    pub http_client: HttpClient,
}

impl AssetsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Retrieve a paginated list of assets with optional filtering and sorting. Assets include documents, presentations, spreadsheets, images, videos, and other file types managed by Athena Intelligence. Pass parent_folder_id to list one folder's direct children (not its whole subtree), or filters.parent_folder_id = null to list assets in no folder.
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum number of assets to return per page (1-500)
    /// * `offset` - Number of assets to skip for pagination
    /// * `filters` - JSON string of filter criteria. Supports: created_by_id, created_by_email, tags, created_after/before, updated_after/before, title_substring, is_archived, is_hidden, athena_metadata, media_type, athena_converted_type, athena_original_type, summary_ready, summary_status, workspace_id, parent_folder_id (a folder id lists its direct children; null lists assets in no folder)
    /// * `sort` - JSON string of sort criteria: [{"field": "updated_at", "direction": "desc"}]. Supported fields: created_by_id, created_by_email, created_at, updated_at, is_archived, is_hidden, summary_ready, summary_status
    /// * `workspace_id` - Workspace to list assets from. Caller must be a member.
    /// * `parent_folder_id` - Only list the direct children of this folder (not its whole subtree). Only assets you can access are returned. To list assets in no folder, pass filters.parent_folder_id = null instead.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list(
        &self,
        request: &AssetsListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedAssetsOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/assets",
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .int("offset", request.offset.clone())
                    .serialize("filters", request.filters.clone())
                    .serialize("sort", request.sort.clone())
                    .serialize("workspace_id", request.workspace_id.clone())
                    .serialize("parent_folder_id", request.parent_folder_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Convert an uploaded Excel (.xlsx) asset into an editable Athena sheet — the same conversion the Athena UI performs. By default a new sheet asset is created alongside the source Excel asset; pass run_async for large workbooks to get the sheet immediately and poll its athena_metadata.conversionStatus for completion. With in_place the uploaded file itself becomes the sheet and keeps its asset id (sheet_asset_id is excel_asset_id, and no second asset is created); poll that asset until its media_type is 'athena/spreadsheet', or until athena_metadata.sheet_upload_conversion.status is 'failed' or 'skipped'.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn convert_excel_to_sheet(
        &self,
        request: &ConvertExcelToSheetRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<ConvertExcelToSheetResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "api/v0/assets/convert-excel-to-sheet",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Create a new asset such as a spreadsheet, document, folder, database, computer, user interface, skill, collab agent, figure, Word document, presentation, generic doc (admin-only), graphic (a blank vector graphic, made only by an agent's run; not available yet: 403), motion graphic (animated layers on a timeline, made only by an agent's run; not generally available yet: only app.athenaintel.com opens one), by that same rule a film, audio mix, design, animation or layout, or a Grid (a table that finds its own rows on the web), in your workspace with your current permissions. Computer assets return 202 after durable submission, which commits the asset and initialization delivery intent together. Runtime provisioning continues asynchronously. Inspect the returned asset ID for progress instead of repeating creation. Computers accept the same configuration as the Athena UI's creation dialog: template, provider, cpu, memory (GiB), disk (GiB) and env_vars. Sizes must be offered by the environment's computer resource policy, and only admins may pick a size other than the template default (403 otherwise). In capability enforce mode, computer creation requires computer.create and returns 403 when denied. Databases accept suspend_timeout_seconds, the auto-suspend window from the database's Settings in Athena: 0 keeps the database running (it never suspends, and keeps using capacity), otherwise 60 to 86400 seconds. A database is provisioned in the background: poll GET /api/v0/databases/{asset_id}/compute-status until it reports running or suspended. Figures take figure_config, a FigureSpec (kind, rendered and provenance, plus spec or chart), validated as the Athena UI's figures are. A word_document is a Word document holding Athena's default template, and a presentation is a blank widescreen PPTX Studio deck (the workspace's default template is not applied): Athena creates each with its own studio credential, as your write, and answers once the studio has seeded it (502, keeping nothing, when PPTX Studio could not seed a deck). Edit them through DOCX Studio or PPTX Studio with a token from POST /api/v0/assets/{asset_id}/studio-token. From an agent run (a verified X-Athena-Session-Credential), their first write also records the run, and a presentation takes the create_presentation_pptx_studio tool policy. Without workspace_id the asset is created in the workspace of parent_folder_id when one is given, otherwise in your current workspace; you must be a member of that workspace. Send an `Idempotency-Key` header to make the create safe to retry: if the response is lost, repeating the identical request with the same key answers with the asset the first request created (with an `Idempotency-Replayed: true` header and its original status) instead of creating another. A key is private to you, the workspace the asset is created in and the asset type: another user, another workspace or another type with the same key creates its own asset. A retry that arrives while the first request is still creating gets 409 (`idempotency_key_in_progress`, with Retry-After); reusing a key with different parameters is rejected with 422; a key whose asset you can no longer open, or that is archived, gets 409 (`idempotency_key_reused`). Keys are kept for 24 hours. GET /api/v0/assets/create/capabilities names `create-idempotency-keys` once every server of this Athena honours them.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create(
        &self,
        request: &CreateAssetRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<CreateAssetResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "api/v0/assets/create",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Create a Word document from a .docx file, or a presentation from a PowerPoint presentation, show or template (.pptx, .pptm, .ppsx, .ppsm, .potx, .potm), holding that file's content: the asset Athena makes when you create one from a file in the app. Athena imports the file through DOCX Studio or PPTX Studio with its own studio credential, as your write, and answers once the asset is ready (a large deck can take a few minutes). A PowerPoint 97-2003 presentation or show (.ppt, .pps) makes a presentation too: PPTX Studio converts it to .pptx first, as PowerPoint for the web does to edit one, and the presentation's import report says so. A macro-enabled file keeps its macros, never run, and the presentation downloads in the file's own format. A Markdown (.md, .markdown) or plain-text (.txt, .text) file becomes an Athena document, its Markdown rendered (headings, lists, tables, links) and plain text one paragraph per line, and an HTML (.html, .htm) file becomes a user interface: Athena stores the file and converts it in place in the request, as the app's Convert to does, so the original upload stays downloadable from the new asset's Versions pane. A Markdown or text file may be up to 2 MiB and an HTML file up to 5 MiB. An Excel workbook (.xlsx, up to 128 MiB) becomes a spreadsheet, the Athena sheet an .xlsx uploaded in the app becomes: Athena stores the file, XLSX Studio imports it into the same asset, and the answer comes once the spreadsheet is ready, the original upload downloadable from its Versions pane. One still importing after about 50 seconds answers 504 with detail {code: import_still_running, asset_id}: that asset is the uploaded workbook until its import makes it a spreadsheet, so read it for the outcome. A workbook locked with a password or by its organization's information protection answers 422 before anything is stored (code password_protected or rights_managed), and one XLSX Studio cannot take answers 422 with the conversion's reason as code (not_ooxml, file_too_large). Nothing is left behind when the import or conversion fails. The file's name decides the type; the title defaults to the name without its extension. Gates are those of POST /api/v0/assets/create: membership in the workspace (workspace_id, else parent_folder_id's, else your current one) and EDIT on parent_folder_id. With source_asset_id (an asset you can read, for example the document the file was exported from) and no parent_folder_id, the new asset goes into the source's folder when you may create there, otherwise at your root. Unlike POST /api/v0/tools/file/save, which stores the file itself and turns an Office upload into its editable type in the background, this makes the editable asset in the request and keeps no file asset. A Word file may be up to 100 MB, Word for the web's limit, a PowerPoint file up to 5,000,000,000 bytes (100 MiB in a deployment that does not import PowerPoint files by reference; one over 100 MiB is stored first and PPTX Studio copies it from there). A Word file gets the app's upload checks before anything is created, and one it refuses answers 422 with detail {code, message}: code is password_protected, rights_managed, damaged (unreadable content, which File > Import in the app can recover), format_mismatch (a template or macro-enabled file named .docx), not_ooxml, too_large or uncompressed_too_large, and message says why in Word's words. An Open XML PowerPoint file (.pptx, .potx, .ppsx, .pptm, .potm, .ppsm) locked with a password or by its organization's information protection answers 422 the same way, before anything is created: code password_protected or rights_managed. From an agent run (a verified X-Athena-Session-Credential), a Word document's first write also records the run, a presentation takes the create_presentation_pptx_studio tool policy and a user interface the create_new_user_interface tool policy.
    ///
    /// # Arguments
    ///
    /// * `title` - Title for the new asset; defaults to the file's name
    /// * `parent_folder_id` - ID of the folder to create the asset in
    /// * `workspace_id` - ID of the workspace to create the asset in; defaults to the workspace of parent_folder_id, else your current workspace
    /// * `source_asset_id` - An asset you can read that the file came from; without parent_folder_id the new asset goes next to it when you may create there
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create_from_file(
        &self,
        request: &CreateFromFileRequest,
        options: Option<RequestOptions>,
    ) -> Result<CreateAssetResponseOut, ApiError> {
        self.http_client
            .execute_multipart_request(
                Method::POST,
                "api/v0/assets/create-from-file",
                request.clone().to_multipart(),
                QueryBuilder::new()
                    .serialize("title", request.title.clone())
                    .serialize("parent_folder_id", request.parent_folder_id.clone())
                    .serialize("workspace_id", request.workspace_id.clone())
                    .serialize("source_asset_id", request.source_asset_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// What POST /api/v0/assets/create takes beyond its documented body, by capability name. `create-idempotency-keys`: every server of this Athena honours the create's Idempotency-Key, so a create whose answer was lost (a timeout, a dropped connection, a gateway's 502, 503 or 504) may be sent again with the same key and is answered with the asset the first request made. A server names nothing for 30 minutes after it starts, longer than a rollout takes, so a client never sends a create again while a server that would create a second asset can still receive it. The answer says what this Athena's code does, never anything about you or your data, and is never cached.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_create_capabilities(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<CreateCapabilitiesResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/assets/create/capabilities",
                None,
                None,
                options,
            )
            .await
    }

    /// Create a new project with custom metadata. Projects can be typed (e.g., 'candidate', 'user', 'company') and include flexible custom metadata for storing additional information.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create_project(
        &self,
        request: &CreateProjectRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<CreateProjectResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "api/v0/assets/create_project",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Duplicate an asset using the same duplication service used by the Athena UI. Optionally target a workspace and/or destination folder.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn duplicate(
        &self,
        request: &DuplicateAssetRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<DuplicateAssetResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "api/v0/assets/duplicate",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Mint a one-time link that takes one file without an API key, for a caller that can run a shell command but holds no key, such as an agent connected through an Athena MCP server. The file's name decides what it becomes, as with POST /api/v0/assets/create-from-file: a .md, .markdown, .txt or .text file an Athena document, a .html or .htm file a user interface, a .docx file a Word document and a .pptx, .pptm, .ppsx, .ppsm, .potx, .potm, .ppt or .pps file a presentation. The gates of create-from-file run now (membership in the workspace, EDIT on parent_folder_id, the deployment's offering, an agent run's tool policy) and again when the file arrives. Send the file's bytes as the body of one PUT to upload_url with the X-Athena-Upload-Token header (the curl field is that command); its answer is the new asset. A link works once, for 15 minutes.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create_upload_link(
        &self,
        request: &CreateUploadLinkRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<UploadLinkResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "api/v0/assets/upload-links",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Send one file through a link from POST /api/v0/assets/upload-links: the body is the file's bytes and X-Athena-Upload-Token the link's credential; no API key is needed. Athena runs POST /api/v0/assets/create-from-file as the person who asked for the link, with every gate again (an agent run's tool policy included), and answers with the new asset. A link works once: the first upload spends it, whatever its answer. A body sent in pieces (Transfer-Encoding: chunked, no Content-Length) may name its length in X-Athena-Upload-Length: it is then refused past its limit, or for want of room, before the link is spent, and must be that long.
    ///
    /// # Arguments
    ///
    /// * `link_id` - The link's id, the last segment of its upload_url
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn upload_through_link(
        &self,
        link_id: &str,
        request: &Vec<u8>,
        options: Option<RequestOptions>,
    ) -> Result<CreateAssetResponseOut, ApiError> {
        self.http_client
            .execute_bytes_request(
                Method::PUT,
                &format!("api/v0/assets/upload-links/{}", link_id),
                Some(request.to_vec()),
                None,
                options,
            )
            .await
    }

    /// Retrieve a single asset by its ID. Returns comprehensive metadata including creation info, tags, timestamps, media type, and AI-generated summary.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - Unique identifier of the asset to retrieve
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<PublicAssetOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/assets/{}", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Update an asset's display title. This supports folders and all other asset types the caller can edit, and applies the same rename side effects as the Athena application. Only the title changes: to change a skill's or collab agent's content, use PUT /api/v0/assets/{asset_id}/skill-config or /api/v0/assets/{asset_id}/agent-config.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - Unique identifier of the asset to rename
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn rename(
        &self,
        asset_id: &str,
        request: &RenameAssetRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<RenameAssetResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("api/v0/assets/{}", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Read the access that you, or another user, have on an asset, and every grant that gives it. The level is what Athena's permission checks decide for the user in the asset's own workspace, whichever workspace is active for your key: 'view' can open the asset, 'edit' can also change it and manage its sharing, 'owner' created it and can edit it, and 'none' cannot open it. Each source names one grant: 'owner', 'direct' (shared with the user), 'group' (shared with a workspace group the user belongs to), 'workspace' (shared with the whole workspace), 'drive' (a role on the drive) or 'other' (access the share list does not hold, for example an environment admin). A folder's sharing reaches each asset inside it as that asset's own share, so a 'workspace' source on a sub-folder shows that a share of its parent folder reached it. Without user_id the route reads your own access; you need view access to the asset and membership in its workspace. To read another user's access, pass their user_id; you need edit access to the asset, as for sharing it. A user who is not a member of the asset's workspace, or who does not exist, reads as 'none' with is_member false. A suspended member reads as 'none' with no sources, and is_member still reports their membership. When a permission check cannot be answered (for example on an asset in a drive while the authorization service is unavailable), the route answers 503 and never a level. The route never changes a permission.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - Unique identifier of the asset
    /// * `user_id` - The user whose access to read. Leave it out to read your own. Reading another user's access needs edit access to the asset.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_access(
        &self,
        asset_id: &str,
        request: &GetAccessQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AssetAccessOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/assets/{}/access", asset_id),
                None,
                QueryBuilder::new()
                    .serialize("user_id", request.user_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Admin only. List the edit history of a collaborative asset, newest first: who edited it, when, and under which agent/session attribution. Works for every collaborative asset type. Each item's from_clock/to_clock identify the edit for the companion delta endpoint, which reports what actually changed.
    ///
    /// # Arguments
    ///
    /// * `limit` - Maximum items to return.
    /// * `to_clock` - Return only items at or before this clock. Pass the previous response's next_page_to_clock to page backwards through history.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_activity(
        &self,
        asset_id: &str,
        request: &ListActivityQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AssetActivityResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/assets/{}/activity", asset_id),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .serialize("to_clock", request.to_clock.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Admin only. Report what changed between two Keryx clocks — for spreadsheets, the per-cell before/after values and links (old_hyperlink / new_hyperlink: a URL, or #Sheet!A1 for a place in the workbook; a link changed on text that stays is a modified cell with equal values, and a link on a cell with no text is an added or deleted cell with an empty value) and row/column inserts and deletes (axis_changes); for documents, the inserted and deleted text; for presentations, the affected slides. Take the clocks from the activity endpoint. Computed by the same differ the in-app Activity pane renders, so the payload matches what a user sees. Always inspect delta.coverage: caps and non-decodable bulk regions are reported there rather than silently omitted.
    ///
    /// # Arguments
    ///
    /// * `from` - Start clock, from an activity item's from_clock.
    /// * `to` - End clock, from the same activity item's to_clock.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_activity_delta(
        &self,
        asset_id: &str,
        request: &GetActivityDeltaQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AssetActivityDeltaResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/assets/{}/activity/delta", asset_id),
                None,
                QueryBuilder::new()
                    .int("from", request.from.clone())
                    .int("to", request.to.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Admin only. Batch form of the activity-delta endpoint: diff several clock ranges in one request. Prefer this when walking a whole log — one call computes every range in a single pass over the document instead of one request each (up to 25 per call). Results come back in request order, and a range that could not be read carries its own `error` instead of failing the batch. Same payload and `coverage` semantics as the single-range endpoint.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_activity_deltas(
        &self,
        asset_id: &str,
        request: &AssetActivityDeltaBatchRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<AssetActivityDeltaResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/assets/{}/activity/deltas", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Read a collab agent's whole configuration: its own fields, its system prompt, each channel's settings (channel_overrides), and the voice model every voice channel runs on with where that model comes from. draft is the live draft the Athena editor shows and PUT /api/v0/assets/{asset_id}/agent-config writes; published is the configuration the agent's runs use; unpublished_changes lists what the draft changed since the publish. Requires view access to the asset. The draft of a published agent is returned only to a caller who can edit it: anyone else who can view the agent gets published alone. An agent never published runs from its draft, so everyone who can view it gets the draft. The voice model of voice in chat (default_voice) is settable per agent: write channel_overrides {"default_voice": {"model": "<id>"}} with one of its choices. Phone calls and meetings run one voice model per deployment where the deployment sets it (source deployment, settable_per_agent false): it is readable here and cannot be set per agent. phone_line says which model the agent's phone number answers on, which is fixed when the agent is published or its number attached, and what publishing again would change.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - ID of the collab agent to read
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_agent_config(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<AgentConfigResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/assets/{}/agent-config", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Write a collab agent's configuration (system prompt, model, tools, sources, behavior and channel settings) to its draft. Only the fields you send change; an omitted field keeps its current value, and a list or text field you send replaces the old one whole. The write goes to the live draft, the same draft the Athena editor shows, under the asset's existing id. Once the asset has been published, runs keep using the published version until you publish the draft with POST /api/v0/assets/{asset_id}/publish; one never published runs from its draft. Requires edit access to the asset; an archived asset is refused with 409. Unknown fields are refused with 422. A model must be available in the agent's workspace (422 otherwise); model is the one the agent's text runs use, so a voice model sent there is refused with where it goes instead. Tool or toolkit IDs the registry does not know are written and reported under warnings. A source (collab_source:<asset_id>) or Tool Asset (tool:<asset_id>) the agent does not already hold must be one the caller can open: one they cannot open, or an archived one, is refused with 403 naming it, and nothing is written. A new name also becomes the asset title. channel_overrides writes each channel's settings in the same write, in the shape the GET of this path returns them; a setting the channel does not take is refused with 422 and nothing is written, and one a run will not apply (a phone or meeting model where the deployment sets it, a text channel's replacement of the agent's own prompt or tools) is written and reported under warnings. Turning a channel's allowExternalViewers on takes a signed-in person (403 for an API key). The agent's email address and its outbound approval recipients are not set here.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - ID of the collab agent to update
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn update_agent_config(
        &self,
        asset_id: &str,
        request: &UpdateAgentConfigRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<UpdateAssetConfigResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("api/v0/assets/{}/agent-config", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Archive an asset by its ID. The asset will be hidden from active listings (e.g. GET /assets with default filters) but can still be retrieved directly by ID. For folders, all children are also archived recursively. For meetings, associated sub-assets (recordings, transcripts) are archived as well. Only the creator of the asset can archive it.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - Unique identifier of the asset to archive
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn archive(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ArchiveAssetResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/assets/{}/archive", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Mint a short-lived Keryx capability token for a Generic Doc, a Notepad, a canvas, a text file, a notebook or a spreadsheet, enabling a live collaborative connection over WebSocket and REST. On a Generic Doc, anyone who can view the asset gets a read-only token; a read-write token is issued to whoever can edit it. On a Notepad (asset type `document`), a canvas, a text file (`txt`, `markdown`, `json`, `yaml`, `python`) or a notebook, only a signed-in person's own session is accepted, sent as a bearer token, and API keys are refused with 403: the person gets a read-write token when they can edit it and a read-only one when they can only view it, or when a Notepad takes suggestions only. An HTML file and a file that follows a GitHub repository are refused (403), and an uploaded notebook file answers 409 until someone starts editing it in Athena. A text file's live document holds the file's text once anyone has opened it to edit, this call with `edit` included; before that a read-only token opens an empty document, and the file's text is what the asset's download returns. A spreadsheet is opened by a signed-in person alone too, and only to read: its token is read-only whatever is asked, for the people who can edit it as well. Its request names the cell format the app's engine reads (`sheet_cells`), and its answer carries the engine's license key. No other asset type is eligible. `branch` (experimental) opens the person's own suggestion on a Notepad in place of its live version. The requested access is a ceiling, clamped to what the caller may hold. An asset the caller cannot view answers 404. Limited to 60 mints per person per document per minute (429 with Retry-After).
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create_collab_token(
        &self,
        asset_id: &str,
        request: &CollabTokenRequest,
        options: Option<RequestOptions>,
    ) -> Result<CollabTokenResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/assets/{}/collab-token", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Turn an uploaded HTML file into a user interface (an app) under its own id — the conversion the Athena app's Convert to user interface performs. The asset keeps its id, folder, links and sharing (its title drops the .html extension), and no second asset is created. An uploaded HTML file stays a file until a request like this one asks: nothing converts on its own. The switch is one-way; the original upload stays downloadable from the asset's Versions pane. Requires edit access to the file. Idempotent: an asset that already is a user interface is answered as it is, with converted false. A refused conversion answers with a detail object: code CONVERSION_REFUSED, the reason, and a message saying why.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - ID of the uploaded HTML file to turn into a user interface
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn convert_to_user_interface(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<ConvertToUserInterfaceResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/assets/{}/convert-to-user-interface", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Download an asset's file exactly as Athena stores or serves it — no type coercion, no pagination. Native collaborative assets are converted from live content to their canonical Office format: Athena documents download as .docx, spreadsheets as .xlsx (round-trip faithful — string identifiers, leading zeros, and number formats are preserved), PPTX Studio presentations and Word documents export their live studio content as .pptx/.docx. Uploaded files stream their original bytes. The response sets Content-Disposition with a filename derived from the asset title and media type. With `live_sync=true`, a spreadsheet's .xlsx, a PPTX Studio presentation's .pptx or a Word document's .docx also carries the Athena for Office add-in's link record, so opening it in Excel, PowerPoint or Word with the add-in installed starts syncing it with the asset; other asset types ignore the flag. A Word document's live-sync copy requires EDIT. With `read_only=true`, a Word document downloads as a plain .docx that Word offers to open read-only (Read-only recommended) and that carries no live-sync link; it requires VIEW, like every download, and cannot be combined with `live_sync`. With `output_type=pdf`, a Notepad downloads as a PDF instead, on the `paper_size` and at the `scale` asked for; every other asset type refuses it.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - Unique identifier of the asset to download
    /// * `live_sync` - Office live sync: when true and the asset is an Athena spreadsheet, a PPTX Studio presentation or a Word document, the downloaded .xlsx / .pptx / .docx carries the Athena for Office add-in's link record and opens already syncing with this asset; a Word document's requires EDIT access. Ignored for every other asset type.
    /// * `read_only` - Read-only copy: when true and the asset is a Word document, the downloaded .docx carries no live-sync link and Word's Read-only recommended setting, so Word offers to open it read-only. Cannot be combined with `live_sync`. Ignored for every other asset type.
    /// * `addin_id` - GUID of the installed add-in manifest the live-sync record should reference (defaults to this deployment's Athena add-in). Only read together with `live_sync`; use it to target a preview-channel sideload.
    /// * `output_type` - `pdf` downloads a Notepad as a PDF of the page as it reads now instead of a .docx. A 400 for every other asset type.
    /// * `paper_size` - The PDF's paper, upright, with one-inch margins. Only read together with `output_type=pdf`.
    /// * `scale` - The size of what is on the PDF's pages, in percent: below 100 fits more on a page. The paper and its margins stay as they are. Only read together with `output_type=pdf`.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Streaming file download (use .into_bytes() to collect or stream chunks)
    pub async fn download(
        &self,
        asset_id: &str,
        request: &AssetsDownloadQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<ByteStream, ApiError> {
        self.http_client
            .execute_stream_request(
                Method::GET,
                &format!("api/v0/assets/{}/download", asset_id),
                None,
                QueryBuilder::new()
                    .bool("live_sync", request.live_sync.clone())
                    .bool("read_only", request.read_only.clone())
                    .serialize("addin_id", request.addin_id.clone())
                    .serialize("output_type", request.output_type.clone())
                    .serialize("paper_size", request.paper_size.clone())
                    .int("scale", request.scale.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Move an asset into a folder or to the workspace root. The asset ID determines the workspace used for authorization; parent_folder_id must belong to the same workspace. A move into a drive (target_drive_id, or a parent_folder_id inside a drive) carries the asset's whole folder subtree, so it is refused unless the caller can edit every item in it.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - Unique identifier of the asset to move
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn move_(
        &self,
        asset_id: &str,
        request: &MoveAssetRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<MoveAssetResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/assets/{}/move", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Publish a skill or collab agent so it is live for everyone who uses it. Omit version_id to snapshot and publish the current draft, or pass an existing version to promote it. For a collab agent, pass expected_version_id, the version you saw published, to publish only over it: if another publish landed since, the request is refused with 409 PUBLICATION_MOVED and nothing is published. Requires edit access to the asset.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - ID of the skill or collab agent to publish
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn publish(
        &self,
        asset_id: &str,
        request: &PublishAssetRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<PublishAssetResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/assets/{}/publish", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Share an asset with specific users by email. Only users who have edit access to the asset can share it. You can share with individual users (granting 'view' or 'edit' permission). Sharing with a user who does not have an account will result in an error for that recipient, but other recipients will still be processed.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - Unique identifier of the asset to share
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn share(
        &self,
        asset_id: &str,
        request: &ShareAssetRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<ShareAssetResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/assets/{}/share", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Write a skill's SKILL.md content (name, description, markdown body and the optional frontmatter) to its draft. Only the fields you send change; an omitted field keeps its current value, and a list or text field you send replaces the old one whole. The write goes to the live draft, the same draft the Athena editor shows, under the asset's existing id. Once the asset has been published, runs keep using the published version until you publish the draft with POST /api/v0/assets/{asset_id}/publish; one never published runs from its draft. Requires edit access to the asset; an archived asset is refused with 409. Unknown fields are refused with 422. The frontmatter is validated as it will read after the write; a skill that would not be spec-compliant is refused with 422 and nothing is written. A new name also becomes the asset title.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - ID of the skill to update
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn update_skill_config(
        &self,
        asset_id: &str,
        request: &UpdateSkillConfigRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<UpdateAssetConfigResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("api/v0/assets/{}/skill-config", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Mint a short-lived asset token for the service that edits an asset: a spreadsheet's, a Word document's or a deck's, named in ``audience``. The token names the caller, this asset and one access level, lasts 15 minutes and is good only on that service's routes for this asset, so code (an SDK in a computer, for example) never sends the service a long-lived credential. The answer also gives that service's address on this deployment (``base_url``), for code that was not configured with it. The caller must be able to view the asset and be a member of its workspace; the token is read-write only when the caller can edit the asset and asked for edit. A computer's or session's credential mints tokens for assets of its own workspace only. With audience 'pptx-studio-source' it mints the read-only token the deck editing service reads a spreadsheet, figure or semantic model with for a linked table, OLE object or chart; a recording's token is always that one. Any other asset (another type, a live provider file, or one outside every workspace) is refused with 422.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The spreadsheet, Word document or deck to mint a token for
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create_studio_token(
        &self,
        asset_id: &str,
        request: &Option<StudioTokenRequestIn>,
        options: Option<RequestOptions>,
    ) -> Result<StudioTokenResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/assets/{}/studio-token", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Read a spreadsheet file's contents as rows, every tab: an uploaded .xlsx, .xlsm, .xls, .csv, .tsv or Parquet file, or a linked file in SharePoint, Google Drive, OneDrive or iManage. Excel and Parquet cells keep their types; a CSV or TSV field that reads as a number becomes one. A sheet is read whole up to a safety ceiling, and a file over 40 MB is refused (413). A native Athena spreadsheet answers 409: its contents are the collaborative sheet, which the spreadsheet SDK opens directly. Nothing is written.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The spreadsheet file asset to read
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_workbook(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<FileBackedWorkbookResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/assets/{}/workbook", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Update the workspace-level access on an asset. Needs edit access to the asset. Set 'view' or 'edit' to grant workspace-wide access, which also needs permission to share with the workspace. Set 'none' (or null) to remove the workspace-wide share, as DELETE does; removing a folder's share also removes it from the assets inside the folder. People and groups the asset is shared with directly keep their access.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - Unique identifier of the asset
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn update_workspace_access(
        &self,
        asset_id: &str,
        request: &UpdateWorkspaceAccessRequestIn,
        options: Option<RequestOptions>,
    ) -> Result<WorkspaceAccessResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("api/v0/assets/{}/workspace-access", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Remove the workspace-wide share from an asset, so members of the workspace no longer get access through it. Needs edit access to the asset. Removing a folder's share also removes it from the assets inside the folder. People and groups the asset is shared with directly keep their access. Calling it on an asset with no workspace share, or on one in the trash, succeeds with the same answer.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - Unique identifier of the asset
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn remove_workspace_access(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<WorkspaceAccessResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("api/v0/assets/{}/workspace-access", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Find the assets of one workspace the caller can open, by words, type, who made them, their own favorites, dates and place. Different filters all apply; the values of one are alternatives. Words are looked for in titles, file names, summaries and tags, and a conversation's first and last messages, not in what an asset holds. With no filter it is every asset, the last changed first. Archived assets are never listed, and conversations only when `types` names them (they have their own list, `GET /api/v0/sessions`).
    ///
    /// # Arguments
    ///
    /// * `query` - Words to find: every one must match. `"a phrase"` matches exactly, `a OR b` either, and `-word` leaves out.
    /// * `types` - Only assets of these types, such as `spreadsheet`.
    /// * `created_by` - Only assets these users made: user ids, or `me`.
    /// * `favorites_only` - Only the caller's own favorites.
    /// * `created_after` - Only assets made at or after this ISO 8601 moment.
    /// * `created_before` - Only assets made before this ISO 8601 moment.
    /// * `updated_after` - Only assets last changed at or after this ISO 8601 moment. A published asset counts by when it was published, its draft's editors included.
    /// * `updated_before` - Only assets last changed before this ISO 8601 moment, counted as `updated_after` counts them.
    /// * `parent_folder_id` - Only what sits directly in this folder or, given a drive's id, at that drive's top. `root` is what answers null for both `parent_folder_id` and `drive_id`, such as the top of My Drive or of the Workspace Drive.
    /// * `within_folder_id` - Only what is inside this folder, project or drive, at any depth.
    /// * `sort_by` - What to order by. `relevance` puts the best title match for `query` first, whichever the direction.
    /// * `sort_direction` - `desc`: the newest, or the last by title, first. `updated_at` takes no other.
    /// * `limit` - How many assets to return.
    /// * `cursor` - `next_cursor` of the page before, with the same filters.
    /// * `workspace_id` - The workspace to search; the caller must be a member. Left out, the one the person has selected in Athena.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn search(
        &self,
        request: &AssetsSearchQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<AssetSearchResponseOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/search",
                None,
                QueryBuilder::new()
                    .structured_query("query", request.query.clone())
                    .serialize("types", request.types.clone())
                    .serialize("created_by", request.created_by.clone())
                    .bool("favorites_only", request.favorites_only.clone())
                    .serialize("created_after", request.created_after.clone())
                    .serialize("created_before", request.created_before.clone())
                    .serialize("updated_after", request.updated_after.clone())
                    .serialize("updated_before", request.updated_before.clone())
                    .serialize("parent_folder_id", request.parent_folder_id.clone())
                    .serialize("within_folder_id", request.within_folder_id.clone())
                    .serialize("sort_by", request.sort_by.clone())
                    .serialize("sort_direction", request.sort_direction.clone())
                    .int("limit", request.limit.clone())
                    .serialize("cursor", request.cursor.clone())
                    .serialize("workspace_id", request.workspace_id.clone())
                    .build(),
                options,
            )
            .await
    }
}
