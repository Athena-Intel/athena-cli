# Athena Intelligence API CLI Reference

Full command reference for `athena`.

## Commands

- [`athena agents`](#athena-agents)
- [`athena agents general`](#athena-agents-general)
- [`athena aop`](#athena-aop)
- [`athena api`](#athena-api)
- [`athena approvals`](#athena-approvals)
- [`athena assets`](#athena-assets)
- [`athena automations`](#athena-automations)
- [`athena bundles`](#athena-bundles)
- [`athena capabilities`](#athena-capabilities)
- [`athena collab-agents`](#athena-collab-agents)
- [`athena computer`](#athena-computer)
- [`athena connectors`](#athena-connectors)
- [`athena dashboards`](#athena-dashboards)
- [`athena databases`](#athena-databases)
- [`athena events`](#athena-events)
- [`athena favorites`](#athena-favorites)
- [`athena grids`](#athena-grids)
- [`athena history`](#athena-history)
- [`athena lakehouse-namespaces`](#athena-lakehouse-namespaces)
- [`athena mcp-servers`](#athena-mcp-servers)
- [`athena meetings`](#athena-meetings)
- [`athena notebooks`](#athena-notebooks)
- [`athena presentation`](#athena-presentation)
- [`athena pull-requests`](#athena-pull-requests)
- [`athena query`](#athena-query)
- [`athena recents`](#athena-recents)
- [`athena scripts`](#athena-scripts)
- [`athena semantic-model`](#athena-semantic-model)
- [`athena sessions`](#athena-sessions)
- [`athena subscriptions`](#athena-subscriptions)
- [`athena system`](#athena-system)
- [`athena tasks`](#athena-tasks)
- [`athena threads`](#athena-threads)
- [`athena toolkits`](#athena-toolkits)
- [`athena tools`](#athena-tools)
- [`athena tools agent-identity`](#athena-tools-agent-identity)
- [`athena tools asset-graph`](#athena-tools-asset-graph)
- [`athena tools calendar`](#athena-tools-calendar)
- [`athena tools email`](#athena-tools-email)
- [`athena tools media-generation`](#athena-tools-media-generation)
- [`athena tools olympus-drive`](#athena-tools-olympus-drive)
- [`athena tools sheets`](#athena-tools-sheets)
- [`athena tools structured-data-extractor`](#athena-tools-structured-data-extractor)
- [`athena tools system-operations`](#athena-tools-system-operations)
- [`athena tools tasks`](#athena-tools-tasks)
- [`athena users`](#athena-users)
- [`athena workspaces`](#athena-workspaces)

---

### `athena agents`

#### `athena agents list` `[BETA]`

The agents of one workspace the caller can open, the last changed first: each one's name, what it is for, who made it, whether it is published and whether the caller may edit it. How an agent works (its instructions, model and tools) is not part of it. Archived agents are never listed. To send one a message, `POST /api/v0/collab-agents/{asset_id}/messages`.

`GET /api/v0/agents`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--query` | `string` | No | Words to find in names and tags: every one must match. |
| `--created-by` | `string` | No | Only agents these users made: user ids, or `me`. |
| `--favorites-only` | `boolean` | No | Only the caller's own favorites. |
| `--sort-by` | `updated_at | created_at | title | relevance` | No | What to order by. `title` is the name; `relevance` puts the best match for `query` first, whichever the direction. |
| `--sort-direction` | `asc | desc` | No | `desc`: the newest, or the last by name, first. `updated_at` takes no other. |
| `--limit` | `integer` | No | How many agents to return. |
| `--cursor` | `string` | No | `next_cursor` of the page before, with the same filters. |
| `--workspace-id` | `string` | No | The workspace whose agents to list; the caller must be a member. Left out, the one the person has selected in Athena. |

---

### `athena agents general`

#### `athena agents general invoke` `[BETA]`

Call the general Athena agent synchronously.

Call the agent with the messages list, wait for the agent to complete,
and return the result.

A human message's `additional_kwargs.metadata` keeps the names the
caller sets for itself. Names Athena reserves there for what it writes
itself are not taken from the request; `source` is one of them only
where it holds `voice`, `text` or `voice_delegation`. A message the
thread already holds keeps the thread's value for each, and on any
other human message none is taken from the request.

`POST /api/v0/agents/general/invoke`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena agents general invoke-async` `[BETA]`

Start a general-agent run and return immediately with a `thread_id`. Use this instead of `/agents/general/invoke` for any call that may take more than a few seconds (tool use, multi-step work), so the HTTP connection is never held open past client or proxy timeouts. Poll `GET /threads/{thread_id}/status` until `status` is `completed` or `failed`; pass `include_messages=true` to read the agent's reply. Supply the `thread_id` of a general-agent thread you can access to continue it; 404/403 when it is unknown/not yours, 409 while a run is still in progress on it or while it is archived (restore it to continue it). A human message's `additional_kwargs.metadata` keeps the names the caller sets for itself. Names Athena reserves there for what it writes itself are not taken from the request; `source` is one of them only where it holds `voice`, `text` or `voice_delegation`. A message the thread already holds keeps the thread's value for each, and on any other human message none is taken from the request.

`POST /api/v0/agents/general/invoke-async`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena aop`

#### `athena aop create` `[BETA]`

Create a new AOP (Agent Operating Procedure) asset with the given configuration. The created AOP can then be executed via /aop/execute-async, inspected via /aop/{asset_id}/config, and updated via PUT /aop/{asset_id}/config. Use [[ placeholder ]] syntax in the prompt for user inputs supplied at execution time.

`POST /api/v0/aop/create`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena aop execute` `[DEPRECATED]`

DEPRECATED: This endpoint is deprecated. Please use /aop/execute-async instead for better performance and reliability. Execute an existing Agent Operating Procedure (AOP) asset with optional user inputs. AOPs are pre-configured AI workflows that can perform complex tasks like research, analysis, and content generation.

`POST /api/v0/aop/execute`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena aop execute-async` `[BETA]`

Start execution of an Agent Operating Procedure (AOP) asset asynchronously. Returns immediately with a thread_id for tracking execution progress without waiting for completion. Send an `Idempotency-Key` header to make the launch safe to retry: if the response is lost, repeating the identical request with the same key returns the original `thread_id` (with `deduplicated: true`) instead of starting a second run. Keys are private to your account; reusing a key with different parameters is rejected with 422, and a retry that races the first attempt gets 409.

`POST /api/v0/aop/execute-async`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--idempotency-key` | `string` | No | Optional caller-chosen key that makes this launch safe to retry. Repeating the identical request with the same key replays the original response instead of starting another run. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena aop execute-batch` `[BETA]`

Start many Agent Operating Procedure (AOP) runs under one batch handle. Each run is queued exactly like `POST /aop/execute-async`; the response returns a `batch_id` so the caller polls `GET /aop/batches/{batch_id}` once per batch instead of once per thread. Pass the `batch_id` back to append more runs to the same batch. Runs are launched independently: a run that fails to launch is reported with an error and does not stop the others. Runs are idempotent within a batch: a run whose `idempotency_key` (or, when omitted, `client_ref`) was already launched into the same batch with the same parameters is not started again; its original outcome is replayed with `deduplicated: true`. Send an `Idempotency-Key` header to make the request itself safe to retry when its response is lost. Without the header, a request that has no `batch_id` starts a new batch each time, so a retry starts every run again. With the header, the key identifies the batch for your account: the same request sent again returns the same `batch_id` and replays each run that launched. A run that has neither `idempotency_key` nor `client_ref` is then identified by the key and its position in `runs`, so keep the order of `runs` in a retry. Use a new key for each new request: under a key that was used before, a run whose parameters changed is reported with an error and not started, and a run the key has not launched is started in the same batch. If the request is sent again while the first is still launching, a run the first has not finished launching is reported with an error saying it is still being launched and is not started again; send the request again later to get its outcome. Keys are private to your account.

`POST /api/v0/aop/execute-batch`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--idempotency-key` | `string` | No | Optional caller-chosen key that makes this request safe to retry. A request without `batch_id` sent again with the same key uses the same batch, and each run that launched is replayed instead of started again. Use a new key for each new request. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena aop get-batch-status` `[BETA]`

Aggregate lifecycle status of every run launched under a batch handle from `POST /aop/execute-batch`: counts per canonical run status, an `is_complete` flag, and a cursor-paged list of runs. Poll this once per batch instead of `GET /threads/{thread_id}/status` per thread; fetch a run's messages from the thread status endpoint only once it is terminal. This read never loads transcripts.

`GET /api/v0/aop/batches/{batch_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--batch-id` | `string` | Yes | Batch handle returned by execute-batch |
| `--status` | `string` | No | Which runs to list: `terminal` (completed/failed/canceled), `active` (everything else) or `all`. Counts always cover the whole batch. |
| `--cursor` | `string` | No | `next_cursor` from the previous page |
| `--limit` | `integer` | No | Maximum runs to return in this page |

#### `athena aop get-config` `[BETA]`

Retrieve the full configuration of an AOP asset by its ID. Returns prompt, agent config, structured output schema, and other settings.

`GET /api/v0/aop/{asset_id}/config`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the AOP asset |

#### `athena aop update-config` `[BETA]`

Overwrite the configuration of an existing AOP asset. Replaces the entire AOP configuration (prompt, agent config, structured output, etc.) with the provided values. Fields not included in the request body will be reset to their defaults, except user_notification_configs, which is preserved from the existing configuration when omitted; send an explicit null to clear it. Parts of the AOP this request has no field for (its checks, for example) are not replaced and stay as they are. The update is rejected with 400 when the configuration would enable more tools at run time than the per-run limit, counting every tool of each toolkit @mentioned in the prompt; the detail names toolkits to remove and the existing configuration is left untouched. A person's update (a signed-in session or the person's own API key) publishes at once, so an update that would give runs tools the published version does not (resolved as runs resolve them, the assigned agent's tools included) is rejected with 409 and nothing is changed unless confirm_sensitive is true; the detail names the added tools. A caller that may not publish (a credential a runtime holds: a computer's, a session VM's, a notebook kernel's, a user interface preview's) gets its update saved as a draft and a 403 whose detail says so; a person publishes the draft from the AOP. For now a staff impersonation (dashboard or in-app) is refused the same way: its update is saved as a draft and the route answers 403, until the central staff-acts-for-customer verdict admits a verified staff impersonation.

`PUT /api/v0/aop/{asset_id}/config`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the AOP asset to update |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena api`

#### `athena api query-range-api-v0-tools-sheets-range-query-post`

Query a range of cells from an Athena spreadsheet.

`POST /api/v0/tools/sheets/range/query`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena api retry-aop-execution-api-v0-aop-retry-post`

Retry a failed AOP execution.

Looks up the failed session, extracts the original AOP asset and trigger
type, then sends a new Inngest execution event. Auth: session owner or admin.
The retry runs the version of the AOP the failed run ran, unless
`use_published_version` asks for the version published now. A retry of a
test run is a test run.

`POST /api/v0/aop/retry`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena approvals`

#### `athena approvals decide` `[BETA]`

Record the caller's decision on an active approval; the waiting run resumes once the mode's aggregation settles it. The caller must be one of the approval's listed approvers and still satisfy the selector that named them, and may not decide what they published or started unless the step allows self-approval. An edited_payload is accepted only against the approval's editable_schema; a standing request only when the approval's gate allows standing grants, on an approving option (otherwise 400 with detail.reason standing_not_allowed). Every refusal carries detail.reason with the decision service's code. Where the installation enforces passkey checks, an approve needs a check covering this decision in the X-Athena-Decision-Check header (otherwise 403 with detail.reason decision_check_required), and the person's device key may then decide with one.

`POST /api/v0/approvals/{approval_id}/decide`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--approval-id` | `string` | Yes | Unique identifier of the approval |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena approvals get` `[BETA]`

One approval with its decisions and deliveries. The approval must be of the caller's workspace and the caller named on it (an approver, or the publisher or starter it gates) or a viewer of its automation; anything else is 404.

`GET /api/v0/approvals/{approval_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--approval-id` | `string` | Yes | Unique identifier of the approval |

#### `athena approvals list` `[BETA]`

The caller's approval inbox across subject kinds: the approvals of the caller's workspace that name the caller as an approver, newest first, each with its decisions and deliveries. Session interrupts projected onto the object appear read-only; decide them in the session. Keyset-paginated: pass the previous page's next_before and next_before_id to continue. `workspace_id` reads the inbox of another workspace the caller is a member of instead of the caller's current one.

`GET /api/v0/approvals`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--subject-kind` | `string` | No | Only these subject kinds (repeat the parameter or separate with commas): automation_step, session_interrupt, publish, proposal |
| `--state` | `string` | No | Only approvals in this state: pending, escalated, decided, expired or invalidated |
| `--limit` | `integer` | No | Page size (1 to 200) |
| `--before` | `string` | No | The previous page's next_before; omit for the first page |
| `--before-id` | `string` | No | The previous page's next_before_id, sent together with before |
| `--workspace-id` | `string` | No | Workspace whose inbox to read; the caller's current workspace when omitted. The caller must be a member |

#### `athena approvals revoke-grant` `[BETA]`

Revoke an approval grant: a standing grant stops admitting runs at once; a one-shot audit row is marked withdrawn. The grant must be of the caller's workspace and scoped to an automation the caller may view; the grantor may revoke their own grant, an editor of the automation anyone's. Idempotent on an already-revoked grant.

`POST /api/v0/approvals/grants/{grant_id}/revoke`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--grant-id` | `string` | Yes | Unique identifier of the approval grant |

---

### `athena assets`

#### `athena assets archive` `[BETA]`

Archive an asset by its ID. The asset will be hidden from active listings (e.g. GET /assets with default filters) but can still be retrieved directly by ID. For folders, all children are also archived recursively. For meetings, associated sub-assets (recordings, transcripts) are archived as well. Only the creator of the asset can archive it.

`POST /api/v0/assets/{asset_id}/archive`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the asset to archive |

#### `athena assets convert-excel-to-sheet` `[BETA]`

Convert an uploaded Excel (.xlsx) asset into an editable Athena sheet — the same conversion the Athena UI performs. By default a new sheet asset is created alongside the source Excel asset; pass run_async for large workbooks to get the sheet immediately and poll its athena_metadata.conversionStatus for completion. With in_place the uploaded file itself becomes the sheet and keeps its asset id (sheet_asset_id is excel_asset_id, and no second asset is created); poll that asset until its media_type is 'athena/spreadsheet', or until athena_metadata.sheet_upload_conversion.status is 'failed' or 'skipped'.

`POST /api/v0/assets/convert-excel-to-sheet`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets convert-to-user-interface` `[BETA]`

Turn an uploaded HTML file into a user interface (an app) under its own id — the conversion the Athena app's Convert to user interface performs. The asset keeps its id, folder, links and sharing (its title drops the .html extension), and no second asset is created. An uploaded HTML file stays a file until a request like this one asks: nothing converts on its own. The switch is one-way; the original upload stays downloadable from the asset's Versions pane. Requires edit access to the file. Idempotent: an asset that already is a user interface is answered as it is, with converted false. A refused conversion answers with a detail object: code CONVERSION_REFUSED, the reason, and a message saying why.

`POST /api/v0/assets/{asset_id}/convert-to-user-interface`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | ID of the uploaded HTML file to turn into a user interface |

#### `athena assets create` `[BETA]`

Create a new asset such as a spreadsheet, document, folder, database, computer, user interface, skill, collab agent, figure, Word document, presentation, generic doc (admin-only), graphic (a blank vector graphic, made only by an agent's run; not available yet: 403), motion graphic (animated layers on a timeline, made only by an agent's run; not generally available yet: only app.athenaintel.com opens one), by that same rule a film, audio mix, design, animation or layout, or a Grid (a table that finds its own rows on the web), in your workspace with your current permissions. Computer assets return 202 after durable submission, which commits the asset and initialization delivery intent together. Runtime provisioning continues asynchronously. Inspect the returned asset ID for progress instead of repeating creation. Computers accept the same configuration as the Athena UI's creation dialog: template, provider, cpu, memory (GiB), disk (GiB) and env_vars. Sizes must be offered by the environment's computer resource policy, and only admins may pick a size other than the template default (403 otherwise). In capability enforce mode, computer creation requires computer.create and returns 403 when denied. Databases accept suspend_timeout_seconds, the auto-suspend window from the database's Settings in Athena: 0 keeps the database running (it never suspends, and keeps using capacity), otherwise 60 to 86400 seconds. A database is provisioned in the background: poll GET /api/v0/databases/{asset_id}/compute-status until it reports running or suspended. Figures take figure_config, a FigureSpec (kind, rendered and provenance, plus spec or chart), validated as the Athena UI's figures are. A word_document is a Word document holding Athena's default template, and a presentation is a blank widescreen PPTX Studio deck (the workspace's default template is not applied): Athena creates each with its own studio credential, as your write, and answers once the studio has seeded it (502, keeping nothing, when PPTX Studio could not seed a deck). Edit them through DOCX Studio or PPTX Studio with a token from POST /api/v0/assets/{asset_id}/studio-token. From an agent run (a verified X-Athena-Session-Credential), their first write also records the run, and a presentation takes the create_presentation_pptx_studio tool policy. Without workspace_id the asset is created in the workspace of parent_folder_id when one is given, otherwise in your current workspace; you must be a member of that workspace. Send an `Idempotency-Key` header to make the create safe to retry: if the response is lost, repeating the identical request with the same key answers with the asset the first request created (with an `Idempotency-Replayed: true` header and its original status) instead of creating another. A key is private to you, the workspace the asset is created in and the asset type: another user, another workspace or another type with the same key creates its own asset. A retry that arrives while the first request is still creating gets 409 (`idempotency_key_in_progress`, with Retry-After); reusing a key with different parameters is rejected with 422; a key whose asset you can no longer open, or that is archived, gets 409 (`idempotency_key_reused`). Keys are kept for 24 hours. GET /api/v0/assets/create/capabilities names `create-idempotency-keys` once every server of this Athena honours them.

`POST /api/v0/assets/create`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--idempotency-key` | `string` | No | Optional caller-chosen key that makes this create safe to retry. Repeating the identical request with the same key, as the same user in the same workspace, answers with the asset the first request created instead of creating another. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets create-collab-token` `[BETA]`

Mint a short-lived Keryx capability token for a Generic Doc, a Notepad, a canvas, a text file, a notebook or a spreadsheet, enabling a live collaborative connection over WebSocket and REST. On a Generic Doc, anyone who can view the asset gets a read-only token; a read-write token is issued to whoever can edit it. On a Notepad (asset type `document`), a canvas, a text file (`txt`, `markdown`, `json`, `yaml`, `python`) or a notebook, only a signed-in person's own session is accepted, sent as a bearer token, and API keys are refused with 403: the person gets a read-write token when they can edit it and a read-only one when they can only view it, or when a Notepad takes suggestions only. An HTML file and a file that follows a GitHub repository are refused (403), and an uploaded notebook file answers 409 until someone starts editing it in Athena. A text file's live document holds the file's text once anyone has opened it to edit, this call with `edit` included; before that a read-only token opens an empty document, and the file's text is what the asset's download returns. A spreadsheet is opened by a signed-in person alone too, and only to read: its token is read-only whatever is asked, for the people who can edit it as well. Its request names the cell format the app's engine reads (`sheet_cells`), and its answer carries the engine's license key. No other asset type is eligible. `branch` (experimental) opens the person's own suggestion on a Notepad in place of its live version. The requested access is a ceiling, clamped to what the caller may hold. An asset the caller cannot view answers 404. Limited to 60 mints per person per document per minute (429 with Retry-After).

`POST /api/v0/assets/{asset_id}/collab-token`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets create-from-file` `[BETA]`

Create a Word document from a .docx file, or a presentation from a PowerPoint presentation, show or template (.pptx, .pptm, .ppsx, .ppsm, .potx, .potm), holding that file's content: the asset Athena makes when you create one from a file in the app. Athena imports the file through DOCX Studio or PPTX Studio with its own studio credential, as your write, and answers once the asset is ready (a large deck can take a few minutes). A PowerPoint 97-2003 presentation or show (.ppt, .pps) makes a presentation too: PPTX Studio converts it to .pptx first, as PowerPoint for the web does to edit one, and the presentation's import report says so. A macro-enabled file keeps its macros, never run, and the presentation downloads in the file's own format. A Markdown (.md, .markdown) or plain-text (.txt, .text) file becomes an Athena document, its Markdown rendered (headings, lists, tables, links) and plain text one paragraph per line, and an HTML (.html, .htm) file becomes a user interface: Athena stores the file and converts it in place in the request, as the app's Convert to does, so the original upload stays downloadable from the new asset's Versions pane. A Markdown or text file may be up to 2 MiB and an HTML file up to 5 MiB. An Excel workbook (.xlsx, up to 128 MiB) becomes a spreadsheet, the Athena sheet an .xlsx uploaded in the app becomes: Athena stores the file, XLSX Studio imports it into the same asset, and the answer comes once the spreadsheet is ready, the original upload downloadable from its Versions pane. One still importing after about 50 seconds answers 504 with detail {code: import_still_running, asset_id}: that asset is the uploaded workbook until its import makes it a spreadsheet, so read it for the outcome. A workbook locked with a password or by its organization's information protection answers 422 before anything is stored (code password_protected or rights_managed), and one XLSX Studio cannot take answers 422 with the conversion's reason as code (not_ooxml, file_too_large). Nothing is left behind when the import or conversion fails. The file's name decides the type; the title defaults to the name without its extension. Gates are those of POST /api/v0/assets/create: membership in the workspace (workspace_id, else parent_folder_id's, else your current one) and EDIT on parent_folder_id. With source_asset_id (an asset you can read, for example the document the file was exported from) and no parent_folder_id, the new asset goes into the source's folder when you may create there, otherwise at your root. Unlike POST /api/v0/tools/file/save, which stores the file itself and turns an Office upload into its editable type in the background, this makes the editable asset in the request and keeps no file asset. A Word file may be up to 100 MB, Word for the web's limit, a PowerPoint file up to 5,000,000,000 bytes (100 MiB in a deployment that does not import PowerPoint files by reference; one over 100 MiB is stored first and PPTX Studio copies it from there). A Word file gets the app's upload checks before anything is created, and one it refuses answers 422 with detail {code, message}: code is password_protected, rights_managed, damaged (unreadable content, which File > Import in the app can recover), format_mismatch (a template or macro-enabled file named .docx), not_ooxml, too_large or uncompressed_too_large, and message says why in Word's words. An Open XML PowerPoint file (.pptx, .potx, .ppsx, .pptm, .potm, .ppsm) locked with a password or by its organization's information protection answers 422 the same way, before anything is created: code password_protected or rights_managed. From an agent run (a verified X-Athena-Session-Credential), a Word document's first write also records the run, a presentation takes the create_presentation_pptx_studio tool policy and a user interface the create_new_user_interface tool policy.

`POST /api/v0/assets/create-from-file`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--title` | `string` | No | Title for the new asset; defaults to the file's name |
| `--parent-folder-id` | `string` | No | ID of the folder to create the asset in |
| `--workspace-id` | `string` | No | ID of the workspace to create the asset in; defaults to the workspace of parent_folder_id, else your current workspace |
| `--source-asset-id` | `string` | No | An asset you can read that the file came from; without parent_folder_id the new asset goes next to it when you may create there |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets create-project` `[BETA]`

Create a new project with custom metadata. Projects can be typed (e.g., 'candidate', 'user', 'company') and include flexible custom metadata for storing additional information.

`POST /api/v0/assets/create_project`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets create-studio-token` `[BETA]`

Mint a short-lived asset token for the service that edits an asset: a spreadsheet's, a Word document's or a deck's, named in ``audience``. The token names the caller, this asset and one access level, lasts 15 minutes and is good only on that service's routes for this asset, so code (an SDK in a computer, for example) never sends the service a long-lived credential. The answer also gives that service's address on this deployment (``base_url``), for code that was not configured with it. The caller must be able to view the asset and be a member of its workspace; the token is read-write only when the caller can edit the asset and asked for edit. A computer's or session's credential mints tokens for assets of its own workspace only. With audience 'pptx-studio-source' it mints the read-only token the deck editing service reads a spreadsheet, figure or semantic model with for a linked table, OLE object or chart; a recording's token is always that one. Any other asset (another type, a live provider file, or one outside every workspace) is refused with 422.

`POST /api/v0/assets/{asset_id}/studio-token`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The spreadsheet, Word document or deck to mint a token for |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena assets create-upload-link` `[BETA]`

Mint a one-time link that takes one file without an API key, for a caller that can run a shell command but holds no key, such as an agent connected through an Athena MCP server. The file's name decides what it becomes, as with POST /api/v0/assets/create-from-file: a .md, .markdown, .txt or .text file an Athena document, a .html or .htm file a user interface, a .docx file a Word document and a .pptx, .pptm, .ppsx, .ppsm, .potx, .potm, .ppt or .pps file a presentation. The gates of create-from-file run now (membership in the workspace, EDIT on parent_folder_id, the deployment's offering, an agent run's tool policy) and again when the file arrives. Send the file's bytes as the body of one PUT to upload_url with the X-Athena-Upload-Token header (the curl field is that command); its answer is the new asset. A link works once, for 15 minutes.

`POST /api/v0/assets/upload-links`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets download` `[BETA]`

Download an asset's file exactly as Athena stores or serves it — no type coercion, no pagination. Native collaborative assets are converted from live content to their canonical Office format: Athena documents download as .docx, spreadsheets as .xlsx (round-trip faithful — string identifiers, leading zeros, and number formats are preserved), PPTX Studio presentations and Word documents export their live studio content as .pptx/.docx. Uploaded files stream their original bytes. The response sets Content-Disposition with a filename derived from the asset title and media type. With `live_sync=true`, a spreadsheet's .xlsx, a PPTX Studio presentation's .pptx or a Word document's .docx also carries the Athena for Office add-in's link record, so opening it in Excel, PowerPoint or Word with the add-in installed starts syncing it with the asset; other asset types ignore the flag. A Word document's live-sync copy requires EDIT. With `read_only=true`, a Word document downloads as a plain .docx that Word offers to open read-only (Read-only recommended) and that carries no live-sync link; it requires VIEW, like every download, and cannot be combined with `live_sync`. With `output_type=pdf`, a Notepad downloads as a PDF instead, on the `paper_size` and at the `scale` asked for; every other asset type refuses it.

`GET /api/v0/assets/{asset_id}/download`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the asset to download |
| `--live-sync` | `boolean` | No | Office live sync: when true and the asset is an Athena spreadsheet, a PPTX Studio presentation or a Word document, the downloaded .xlsx / .pptx / .docx carries the Athena for Office add-in's link record and opens already syncing with this asset; a Word document's requires EDIT access. Ignored for every other asset type. |
| `--read-only` | `boolean` | No | Read-only copy: when true and the asset is a Word document, the downloaded .docx carries no live-sync link and Word's Read-only recommended setting, so Word offers to open it read-only. Cannot be combined with `live_sync`. Ignored for every other asset type. |
| `--addin-id` | `string` | No | GUID of the installed add-in manifest the live-sync record should reference (defaults to this deployment's Athena add-in). Only read together with `live_sync`; use it to target a preview-channel sideload. |
| `--output-type` | `string` | No | `pdf` downloads a Notepad as a PDF of the page as it reads now instead of a .docx. A 400 for every other asset type. |
| `--paper-size` | `letter | legal | tabloid | a4 | a3` | No | The PDF's paper, upright, with one-inch margins. Only read together with `output_type=pdf`. |
| `--scale` | `integer` | No | The size of what is on the PDF's pages, in percent: below 100 fits more on a page. The paper and its margins stay as they are. Only read together with `output_type=pdf`. |

#### `athena assets duplicate` `[BETA]`

Duplicate an asset using the same duplication service used by the Athena UI. Optionally target a workspace and/or destination folder.

`POST /api/v0/assets/duplicate`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets get` `[BETA]`

Retrieve a single asset by its ID. Returns comprehensive metadata including creation info, tags, timestamps, media type, and AI-generated summary.

`GET /api/v0/assets/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the asset to retrieve |

#### `athena assets get-access` `[BETA]`

Read the access that you, or another user, have on an asset, and every grant that gives it. The level is what Athena's permission checks decide for the user in the asset's own workspace, whichever workspace is active for your key: 'view' can open the asset, 'edit' can also change it and manage its sharing, 'owner' created it and can edit it, and 'none' cannot open it. Each source names one grant: 'owner', 'direct' (shared with the user), 'group' (shared with a workspace group the user belongs to), 'workspace' (shared with the whole workspace), 'drive' (a role on the drive) or 'other' (access the share list does not hold, for example an environment admin). A folder's sharing reaches each asset inside it as that asset's own share, so a 'workspace' source on a sub-folder shows that a share of its parent folder reached it. Without user_id the route reads your own access; you need view access to the asset and membership in its workspace. To read another user's access, pass their user_id; you need edit access to the asset, as for sharing it. A user who is not a member of the asset's workspace, or who does not exist, reads as 'none' with is_member false. A suspended member reads as 'none' with no sources, and is_member still reports their membership. When a permission check cannot be answered (for example on an asset in a drive while the authorization service is unavailable), the route answers 503 and never a level. The route never changes a permission.

`GET /api/v0/assets/{asset_id}/access`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the asset |
| `--user-id` | `string` | No | The user whose access to read. Leave it out to read your own. Reading another user's access needs edit access to the asset. |

#### `athena assets get-activity-delta` `[BETA]`

Admin only. Report what changed between two Keryx clocks — for spreadsheets, the per-cell before/after values and links (old_hyperlink / new_hyperlink: a URL, or #Sheet!A1 for a place in the workbook; a link changed on text that stays is a modified cell with equal values, and a link on a cell with no text is an added or deleted cell with an empty value) and row/column inserts and deletes (axis_changes); for documents, the inserted and deleted text; for presentations, the affected slides. Take the clocks from the activity endpoint. Computed by the same differ the in-app Activity pane renders, so the payload matches what a user sees. Always inspect delta.coverage: caps and non-decodable bulk regions are reported there rather than silently omitted.

`GET /api/v0/assets/{asset_id}/activity/delta`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--from` | `integer` | Yes | Start clock, from an activity item's from_clock. |
| `--to` | `integer` | Yes | End clock, from the same activity item's to_clock. |

#### `athena assets get-activity-deltas` `[BETA]`

Admin only. Batch form of the activity-delta endpoint: diff several clock ranges in one request. Prefer this when walking a whole log — one call computes every range in a single pass over the document instead of one request each (up to 25 per call). Results come back in request order, and a range that could not be read carries its own `error` instead of failing the batch. Same payload and `coverage` semantics as the single-range endpoint.

`POST /api/v0/assets/{asset_id}/activity/deltas`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets get-agent-config` `[BETA]`

Read a collab agent's whole configuration: its own fields, its system prompt, each channel's settings (channel_overrides), and the voice model every voice channel runs on with where that model comes from. draft is the live draft the Athena editor shows and PUT /api/v0/assets/{asset_id}/agent-config writes; published is the configuration the agent's runs use; unpublished_changes lists what the draft changed since the publish. Requires view access to the asset. The draft of a published agent is returned only to a caller who can edit it: anyone else who can view the agent gets published alone. An agent never published runs from its draft, so everyone who can view it gets the draft. The voice model of voice in chat (default_voice) is settable per agent: write channel_overrides {"default_voice": {"model": "<id>"}} with one of its choices. Phone calls and meetings run one voice model per deployment where the deployment sets it (source deployment, settable_per_agent false): it is readable here and cannot be set per agent. phone_line says which model the agent's phone number answers on, which is fixed when the agent is published or its number attached, and what publishing again would change.

`GET /api/v0/assets/{asset_id}/agent-config`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | ID of the collab agent to read |

#### `athena assets get-create-capabilities` `[BETA]`

What POST /api/v0/assets/create takes beyond its documented body, by capability name. `create-idempotency-keys`: every server of this Athena honours the create's Idempotency-Key, so a create whose answer was lost (a timeout, a dropped connection, a gateway's 502, 503 or 504) may be sent again with the same key and is answered with the asset the first request made. A server names nothing for 30 minutes after it starts, longer than a rollout takes, so a client never sends a create again while a server that would create a second asset can still receive it. The answer says what this Athena's code does, never anything about you or your data, and is never cached.

`GET /api/v0/assets/create/capabilities`

#### `athena assets get-workbook` `[BETA]`

Read a spreadsheet file's contents as rows, every tab: an uploaded .xlsx, .xlsm, .xls, .csv, .tsv or Parquet file, or a linked file in SharePoint, Google Drive, OneDrive or iManage. Excel and Parquet cells keep their types; a CSV or TSV field that reads as a number becomes one. A sheet is read whole up to a safety ceiling, and a file over 40 MB is refused (413). A native Athena spreadsheet answers 409: its contents are the collaborative sheet, which the spreadsheet SDK opens directly. Nothing is written.

`GET /api/v0/assets/{asset_id}/workbook`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The spreadsheet file asset to read |

#### `athena assets list` `[BETA]`

Retrieve a paginated list of assets with optional filtering and sorting. Assets include documents, presentations, spreadsheets, images, videos, and other file types managed by Athena Intelligence. Pass parent_folder_id to list one folder's direct children (not its whole subtree), or filters.parent_folder_id = null to list assets in no folder.

`GET /api/v0/assets`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--limit` | `integer` | No | Maximum number of assets to return per page (1-500) |
| `--offset` | `integer` | No | Number of assets to skip for pagination |
| `--filters` | `string` | No | JSON string of filter criteria. Supports: created_by_id, created_by_email, tags, created_after/before, updated_after/before, title_substring, is_archived, is_hidden, athena_metadata, media_type, athena_converted_type, athena_original_type, summary_ready, summary_status, workspace_id, parent_folder_id (a folder id lists its direct children; null lists assets in no folder) |
| `--sort` | `string` | No | JSON string of sort criteria: [{"field": "updated_at", "direction": "desc"}]. Supported fields: created_by_id, created_by_email, created_at, updated_at, is_archived, is_hidden, summary_ready, summary_status |
| `--workspace-id` | `string` | No | Workspace to list assets from. Caller must be a member. |
| `--parent-folder-id` | `string` | No | Only list the direct children of this folder (not its whole subtree). Only assets you can access are returned. To list assets in no folder, pass filters.parent_folder_id = null instead. |

#### `athena assets list-activity` `[BETA]`

Admin only. List the edit history of a collaborative asset, newest first: who edited it, when, and under which agent/session attribution. Works for every collaborative asset type. Each item's from_clock/to_clock identify the edit for the companion delta endpoint, which reports what actually changed.

`GET /api/v0/assets/{asset_id}/activity`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--limit` | `integer` | No | Maximum items to return. |
| `--to-clock` | `string` | No | Return only items at or before this clock. Pass the previous response's next_page_to_clock to page backwards through history. |

#### `athena assets move` `[BETA]`

Move an asset into a folder or to the workspace root. The asset ID determines the workspace used for authorization; parent_folder_id must belong to the same workspace. A move into a drive (target_drive_id, or a parent_folder_id inside a drive) carries the asset's whole folder subtree, so it is refused unless the caller can edit every item in it.

`POST /api/v0/assets/{asset_id}/move`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the asset to move |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets publish` `[BETA]`

Publish a skill or collab agent so it is live for everyone who uses it. Omit version_id to snapshot and publish the current draft, or pass an existing version to promote it. For a collab agent, pass expected_version_id, the version you saw published, to publish only over it: if another publish landed since, the request is refused with 409 PUBLICATION_MOVED and nothing is published. Requires edit access to the asset.

`POST /api/v0/assets/{asset_id}/publish`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | ID of the skill or collab agent to publish |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets remove-workspace-access` `[BETA]`

Remove the workspace-wide share from an asset, so members of the workspace no longer get access through it. Needs edit access to the asset. Removing a folder's share also removes it from the assets inside the folder. People and groups the asset is shared with directly keep their access. Calling it on an asset with no workspace share, or on one in the trash, succeeds with the same answer.

`DELETE /api/v0/assets/{asset_id}/workspace-access`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the asset |

#### `athena assets rename` `[BETA]`

Update an asset's display title. This supports folders and all other asset types the caller can edit, and applies the same rename side effects as the Athena application. Only the title changes: to change a skill's or collab agent's content, use PUT /api/v0/assets/{asset_id}/skill-config or /api/v0/assets/{asset_id}/agent-config.

`PATCH /api/v0/assets/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the asset to rename |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets search` `[BETA]`

Find the assets of one workspace the caller can open, by words, type, who made them, their own favorites, dates and place. Different filters all apply; the values of one are alternatives. Words are looked for in titles, file names, summaries and tags, and a conversation's first and last messages, not in what an asset holds. With no filter it is every asset, the last changed first. Archived assets are never listed, and conversations only when `types` names them (they have their own list, `GET /api/v0/sessions`).

`GET /api/v0/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--query` | `string` | No | Words to find: every one must match. `"a phrase"` matches exactly, `a OR b` either, and `-word` leaves out. |
| `--types` | `string` | No | Only assets of these types, such as `spreadsheet`. |
| `--created-by` | `string` | No | Only assets these users made: user ids, or `me`. |
| `--favorites-only` | `boolean` | No | Only the caller's own favorites. |
| `--created-after` | `string` | No | Only assets made at or after this ISO 8601 moment. |
| `--created-before` | `string` | No | Only assets made before this ISO 8601 moment. |
| `--updated-after` | `string` | No | Only assets last changed at or after this ISO 8601 moment. A published asset counts by when it was published, its draft's editors included. |
| `--updated-before` | `string` | No | Only assets last changed before this ISO 8601 moment, counted as `updated_after` counts them. |
| `--parent-folder-id` | `string` | No | Only what sits directly in this folder or, given a drive's id, at that drive's top. `root` is what answers null for both `parent_folder_id` and `drive_id`, such as the top of My Drive or of the Workspace Drive. |
| `--within-folder-id` | `string` | No | Only what is inside this folder, project or drive, at any depth. |
| `--sort-by` | `updated_at | created_at | title | relevance` | No | What to order by. `relevance` puts the best title match for `query` first, whichever the direction. |
| `--sort-direction` | `asc | desc` | No | `desc`: the newest, or the last by title, first. `updated_at` takes no other. |
| `--limit` | `integer` | No | How many assets to return. |
| `--cursor` | `string` | No | `next_cursor` of the page before, with the same filters. |
| `--workspace-id` | `string` | No | The workspace to search; the caller must be a member. Left out, the one the person has selected in Athena. |

#### `athena assets share` `[BETA]`

Share an asset with specific users by email. Only users who have edit access to the asset can share it. You can share with individual users (granting 'view' or 'edit' permission). Sharing with a user who does not have an account will result in an error for that recipient, but other recipients will still be processed.

`POST /api/v0/assets/{asset_id}/share`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the asset to share |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets update-agent-config` `[BETA]`

Write a collab agent's configuration (system prompt, model, tools, sources, behavior and channel settings) to its draft. Only the fields you send change; an omitted field keeps its current value, and a list or text field you send replaces the old one whole. The write goes to the live draft, the same draft the Athena editor shows, under the asset's existing id. Once the asset has been published, runs keep using the published version until you publish the draft with POST /api/v0/assets/{asset_id}/publish; one never published runs from its draft. Requires edit access to the asset; an archived asset is refused with 409. Unknown fields are refused with 422. A model must be available in the agent's workspace (422 otherwise); model is the one the agent's text runs use, so a voice model sent there is refused with where it goes instead. Tool or toolkit IDs the registry does not know are written and reported under warnings. A source (collab_source:<asset_id>) or Tool Asset (tool:<asset_id>) the agent does not already hold must be one the caller can open: one they cannot open, or an archived one, is refused with 403 naming it, and nothing is written. A new name also becomes the asset title. channel_overrides writes each channel's settings in the same write, in the shape the GET of this path returns them; a setting the channel does not take is refused with 422 and nothing is written, and one a run will not apply (a phone or meeting model where the deployment sets it, a text channel's replacement of the agent's own prompt or tools) is written and reported under warnings. Turning a channel's allowExternalViewers on takes a signed-in person (403 for an API key). The agent's email address and its outbound approval recipients are not set here.

`PUT /api/v0/assets/{asset_id}/agent-config`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | ID of the collab agent to update |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets update-skill-config` `[BETA]`

Write a skill's SKILL.md content (name, description, markdown body and the optional frontmatter) to its draft. Only the fields you send change; an omitted field keeps its current value, and a list or text field you send replaces the old one whole. The write goes to the live draft, the same draft the Athena editor shows, under the asset's existing id. Once the asset has been published, runs keep using the published version until you publish the draft with POST /api/v0/assets/{asset_id}/publish; one never published runs from its draft. Requires edit access to the asset; an archived asset is refused with 409. Unknown fields are refused with 422. The frontmatter is validated as it will read after the write; a skill that would not be spec-compliant is refused with 422 and nothing is written. A new name also becomes the asset title.

`PUT /api/v0/assets/{asset_id}/skill-config`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | ID of the skill to update |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets update-workspace-access` `[BETA]`

Update the workspace-level access on an asset. Needs edit access to the asset. Set 'view' or 'edit' to grant workspace-wide access, which also needs permission to share with the workspace. Set 'none' (or null) to remove the workspace-wide share, as DELETE does; removing a folder's share also removes it from the assets inside the folder. People and groups the asset is shared with directly keep their access.

`PUT /api/v0/assets/{asset_id}/workspace-access`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the asset |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena assets upload-through-link` `[BETA]`

Send one file through a link from POST /api/v0/assets/upload-links: the body is the file's bytes and X-Athena-Upload-Token the link's credential; no API key is needed. Athena runs POST /api/v0/assets/create-from-file as the person who asked for the link, with every gate again (an agent run's tool policy included), and answers with the new asset. A link works once: the first upload spends it, whatever its answer. A body sent in pieces (Transfer-Encoding: chunked, no Content-Length) may name its length in X-Athena-Upload-Length: it is then refused past its limit, or for want of room, before the link is spent, and must be that long.

`PUT /api/v0/assets/upload-links/{link_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--link-id` | `string` | Yes | The link's id, the last segment of its upload_url |
| `--x-athena-upload-token` | `string` | No | The link's one-time credential, from its headers |
| `--x-athena-upload-length` | `string` | No | The file's length in bytes, for a body sent in pieces with no Content-Length; not read beside a Content-Length |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena automations`

#### `athena automations cancel-run` `[BETA]`

Cancel a run: its terminal state, its open steps and the trigger execution that started it are written durably first, then the interpreter is told to stop. Cancelling a run that already ended is a no-op that reports already_terminal.

`POST /api/v0/automations/runs/{run_id}/cancel`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--run-id` | `string` | Yes | Unique identifier of the run |

#### `athena automations create` `[BETA]`

Create an automation asset in the caller's workspace (or the given one), optionally inside a folder and optionally seeded with a draft definition. Nothing runs until the automation is published. A caller who may not use Automations in the workspace gets a 403 whose detail.reason is not_provisioned, not_permitted or workspace_not_enrolled.

`POST /api/v0/automations`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena automations create-follow-up` `[BETA]`

Follow up on a session later, as its owner: creates and publishes a `kind: follow_up` automation that fires once — at an instant (`when.at`), after a delay (`when.after`) or on an event's first occurrence (`when.event_type`, optional CEL `when.match`) — and then continues the session with the note (`then: resume`) or only tells the caller (`then: notify`). The caller must be able to open the session; its home is `project_asset_id`, else the project the session sits in. Refusals are 400 with `detail.code` (`follow_up_when`, `follow_up_in_the_past`, `follow_up_home_required`, `follow_up_home_invalid`, `follow_up_definition_invalid` with `detail.issues`) and 404 for a session the caller cannot open (`follow_up_thread_not_visible`); nothing is written on a refusal.

`POST /api/v0/automations/follow-ups`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena automations decide-approval` `[BETA]`

Record the caller's decision on a pending approval and resume the waiting run. The caller must be one of the approval's listed approvers and may not decide an approval they requested; an option the approval did not offer, or a second decision, is refused with 400. Where the installation enforces passkey checks, an approve needs a check covering this decision in the X-Athena-Decision-Check header (otherwise 403 with detail.reason decision_check_required), and the person's device key may then decide with one.

`POST /api/v0/automations/approvals/{approval_id}/decide`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--approval-id` | `string` | Yes | Unique identifier of the approval |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena automations dry-run` `[BETA]`

Start a dry run of the automation's current version: a rehearsal (`mode: dry_run`) whose read tools and `judge` steps run as the automation and whose every writing tool call, message, event, webhook, non-read request, approval, agent or AOP session, wait and delay is recorded captured instead of happening. It passes the same gates, budget and inputs checks as POST /automations/{asset_id}/run (the same 400 refusals, `detail.code = INVALID_RUN_INPUTS` for inputs the schema refuses) but no concurrency policy, and announces no run event. Returns the run id to poll with GET /automations/runs/{run_id}. An `Idempotency-Key` works as on `run`, in a scope of its own.

`POST /api/v0/automations/{asset_id}/dry-run`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the automation asset |
| `--idempotency-key` | `string` | No | Caller-chosen key that makes the launch safe to retry. A repeated request with the same key and parameters replays the first response instead of queuing another run. |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena automations get` `[BETA]`

Read an automation whole: asset facts, its state (enabled, current version, fingerprint, principal, next fire), the draft definition (from its last saved snapshot when there is one, else the live document), the current published version with its definition, the version history, and every trigger row publish created, paused rows included with their reason.

`GET /api/v0/automations/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the automation asset |

#### `athena automations get-run` `[BETA]`

Read one run and every step attempt recorded for it, in execution order: status, timings, cost, the session a step opened, the approval it waits on, and its error. The run's inputs and events and each step's input, output, session, approval and error message are returned only to the run's subject (who started it, or the owner of the trigger that did) and its participants (its approvers); for everyone else they are null, and a step's error keeps its code.

`GET /api/v0/automations/runs/{run_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--run-id` | `string` | Yes | Unique identifier of the run |

#### `athena automations get-step-output` `[BETA]`

Read the whole output of one step attempt. A step whose output was stored inline answers with that object; a step whose row carries `output_ref` (its `output` is a truncated preview) streams the stored object back, so a multi-megabyte result is never truncated. The step row id is the `step_id`-independent `astep_…` id the run detail lists. Until the attempt has recorded an output the route answers 404, so a 200 body is always one JSON object. Only the run's subject (who started it, or the owner of the trigger that did) and its participants (its approvers) read a step's output; anyone else gets 403.

`GET /api/v0/automations/runs/{run_id}/steps/{step_row_id}/output`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--run-id` | `string` | Yes | Unique identifier of the run |
| `--step-row-id` | `string` | Yes | Row id of the step attempt (`astep_…`) |

#### `athena automations get-webhook` `[BETA]`

Read a published `webhook` trigger's inbound endpoint and its live secret. POST deliveries to the API host plus `path` with the secret in `X-Athena-Hook-Secret` (and optionally an `X-Athena-Hook-Delivery` id that makes retries idempotent); a JSON body reaches the trigger as `event.data.payload`. The secret is minted when the trigger is first published and kept across republishes.

`GET /api/v0/automations/{asset_id}/webhooks/{trigger_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the automation asset |
| `--trigger-id` | `string` | Yes | The `webhook` trigger's id (triggers[].id) |

#### `athena automations instantiate-blueprint` `[BETA]`

Create a new, unpublished automation whose draft is a copy of a blueprint's current version: `blueprint` is dropped, the copy is named `title`, and each `inputs` value becomes the default of the input of that name, checked against the blueprint's `inputs` schema. Nothing runs until the new automation is published. The automation is created in the blueprint's own workspace, and the caller must be able to view the blueprint. A refused value is 400 with `detail.code = INVALID_RUN_INPUTS` and `detail.issues[]` naming each problem's `path` and `message`; an automation that is not a published blueprint, or an archived one, is 400 with `detail.code = BLUEPRINT_REFUSED` and `detail.reason`.

`POST /api/v0/automations/blueprints/{blueprint_asset_id}/instantiate`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--blueprint-asset-id` | `string` | Yes | Unique identifier of the blueprint (an automation asset) |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena automations list` `[BETA]`

List the automations the caller may view in a workspace, most recently updated first, with offset pagination. `blueprint=true` lists only blueprints (published automations whose current version sets `blueprint`, the templates POST /automations/blueprints/{blueprint_asset_id}/instantiate copies); `blueprint=false` lists only the others. An automation the caller may not view is neither listed nor counted. `workspace_id` names the workspace to list; the caller must be a member of it.

`GET /api/v0/automations`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes | Workspace to list; the caller must be a member of it |
| `--blueprint` | `string` | No | true: only blueprints; false: only automations that are not blueprints; omit for both |
| `--limit` | `integer` | No | Maximum number of automations per page (1-200) |
| `--offset` | `integer` | No | Number of automations to skip for pagination |

#### `athena automations list-run-assets` `[BETA]`

List the assets a run created that the caller may view, oldest first: the documents, spreadsheets, presentations and other assets made in the sessions the run's `aop_run` and `agent_run` steps opened, each with the steps whose session made it. Read while a run is going, it lists what exists so far. An asset the caller may not view is left out. An asset a `tool` step created directly is not listed here (its id is in that step's output), nor is one a `call_automation` child run created (read the child run's assets by its own run id). Only the run's subject (who started it, or the owner of the trigger that did) and its participants (its approvers) read a run's assets; anyone else gets 403.

`GET /api/v0/automations/runs/{run_id}/assets`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--run-id` | `string` | Yes | Unique identifier of the run |

#### `athena automations list-runs` `[BETA]`

List the automation's runs, newest first, with offset pagination and an optional run_status filter. Use next_offset for the next page. A run's inputs and starting events are returned only to its subject (who started it, or the owner of the trigger that did) and its participants (its approvers); for everyone else they are null and empty, and the run's status, timing and cost are still returned.

`GET /api/v0/automations/{asset_id}/runs`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the automation asset |
| `--run-status` | `string` | No | Only runs in these statuses (scheduled, queued, running, needs_input, completed, failed, canceled). Repeat the parameter or pass a comma-separated list. |
| `--limit` | `integer` | No | Maximum number of runs per page (1-200) |
| `--offset` | `integer` | No | Number of runs to skip for pagination |

#### `athena automations pause-triggers` `[BETA]`

Pause every live trigger of the automation by hand. Each trigger row is disabled with paused_reason `{type: operator, by, at, message}`; the draft, the versions and a row already paused for another reason are left as they are, and runs already started keep going. Resume with POST /automations/{asset_id}/triggers/resume or a publish. Returns the automation as GET /automations/{asset_id} reads it afterwards.

`POST /api/v0/automations/{asset_id}/triggers/pause`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the automation asset |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena automations publish` `[BETA]`

Compile the draft definition into an immutable, fingerprinted version and materialise its triggers. Idempotent: an unchanged fingerprint records no new version and reconciles the trigger rows in place; triggers that left the definition are paused, never deleted. A definition that does not compile is refused with 400 and every problem listed in detail.issues. When the workspace's approval policy asks for a second person, nothing is published: 202 answers with the publish approval's id, and the draft is published as the caller once that approval is approved.

`POST /api/v0/automations/{asset_id}/publish`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the automation asset |

#### `athena automations redrive-run` `[BETA]`

Redrive a failed or canceled run: a new run of the same pinned version that resumes at one top-level step, with the source's finished step attempts before it copied instead of run again. `from_step_id` names the step; omitted, it is the first top-level step that failed without finishing (a failure inside a container resumes at the container), else the first unfinished one. The source's inputs are re-validated against its version, and the budget and `policies.concurrency` admit the redrive like a manual run. A refusal is 400 with `detail.code = REDRIVE_REFUSED` and `detail.reason` = `redrive_source_not_redrivable` (not failed or canceled, or a child run: redrive its parent), `redrive_point_nested` (redrive the container), `redrive_point_unknown`, `redrive_nothing_left` or `redrive_own_data` (it used its owner's mail and calendar, or read their meeting: neither is redriven). Poll the new run with GET /automations/runs/{run_id}.

`POST /api/v0/automations/runs/{run_id}/redrive`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--run-id` | `string` | Yes | Unique identifier of the run |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena automations republish-version` `[BETA]`

Make a published version current again. The version's definition passes every publish check first; one that no longer publishes is refused with 400 and every problem in detail.issues, and the draft is left as it was. Otherwise the current draft is kept as a snapshot, the version's definition is written into the draft and published the ordinary way, so the result is a new version (none when the latest version already is this definition by this publisher). Answers as POST /automations/{asset_id}/publish does, 202 included when the workspace's approval policy parks the publish.

`POST /api/v0/automations/{asset_id}/versions/{version}/republish`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the automation asset |
| `--version` | `integer` | Yes | The sequential number of the version to republish |

#### `athena automations resume-triggers` `[BETA]`

Re-enable the trigger rows paused for the named reasons: `operator` (a pause by hand), `error` (the failure breaker) or `budget_exceeded` (a budget breach). Rows paused for any other reason are left alone, and a schedule whose instant has passed stays paused with its paired rule. Resuming a budget pause leaves every budget as set: a new run is still refused while a daily cap it pays into is spent. Returns the automation as GET /automations/{asset_id} reads it afterwards.

`POST /api/v0/automations/{asset_id}/triggers/resume`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the automation asset |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena automations rotate-webhook` `[BETA]`

Mint a fresh secret for a published `webhook` trigger and return the endpoint with it. The old secret stops working at once, so update the caller right after. Republishing never rotates the secret.

`POST /api/v0/automations/{asset_id}/webhooks/{trigger_id}/rotate`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the automation asset |
| `--trigger-id` | `string` | Yes | The `webhook` trigger's id (triggers[].id) |

#### `athena automations run` `[BETA]`

Start a manual run of the automation's current version and queue it; returns the run id to poll with GET /automations/runs/{run_id}. The inputs are validated against the version's `inputs` schema with declared defaults filled in; a refusal is 400 with `detail.code = INVALID_RUN_INPUTS`, `detail.issues[]` naming each problem's `path` and `message`, and `detail.subject` = `inputs` (fix the request body) or `schema` (the version's pinned schema is invalid; republish the automation). Also refused with 400 when the automation has no published version, is archived, or automation runs are switched off for the deployment. Send an `Idempotency-Key` header to make the launch safe to retry: repeating the identical request with the same key replays the original response (deduplicated: true) instead of queuing a second run; the same key with different parameters is rejected with 422.

`POST /api/v0/automations/{asset_id}/run`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the automation asset |
| `--idempotency-key` | `string` | No | Caller-chosen key that makes the launch safe to retry. A repeated request with the same key and parameters replays the first response instead of queuing another run. |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena automations update-definition` `[BETA]`

Replace the automation's draft definition: the server-side counterpart of the Definition tab, written into the same collaborative document, so open editors converge on it live. The document is shape-validated (detail.issues lists every problem); tools, cron and expressions are checked at publish. The draft's last saved snapshot is re-pointed at the new draft so publish reads what was written. Nothing runs until the automation is published.

`PUT /api/v0/automations/{asset_id}/definition`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the automation asset |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena bundles`

#### `athena bundles get-descriptor` `[BETA]`

Read what a bundle's track serves in this workspace: the workspace's id, the asset and type behind each member key (and an object type's registry id where the caller may already read it through the records APIs), and each slot's kind and state (filled, not_used or waiting). A slot carries a value only when the bundle declares it for the app, its fill is in force and the caller can open an application the bundle lists: a text value's words, or the asset a pointer names where the caller can open that asset; never a secret, a channel or a database. Production unless track names another. The caller needs view access to the bundle as a member of its workspace; a member the caller can't open is left out. Every refusal is 404, the same answer a key that names nothing gets.

`GET /api/v0/bundles/{bundle_key}/descriptor`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--bundle-key` | `string` | Yes | The bundle's permanent key. |
| `--workspace-id` | `string` | No | The workspace to read in. Optional for a caller with one workspace, and for a credential bound to one; a caller in several names it. The caller must be a member. |
| `--track` | `string` | No | A track's key (production, pilot…): answer what it serves. Production when omitted. The caller must be on the track. |

#### `athena bundles get-member` `[BETA]`

Resolve a bundle member's name, support-desk/support_agent, to this workspace's own asset: its id, type and link, and with track the revision that track serves. The caller needs view access to the bundle as a member of its workspace, and to the member. Every refusal is 404, the same answer a name that doesn't exist gets.

`GET /api/v0/bundles/{bundle_key}/members/{member_key}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--bundle-key` | `string` | Yes | The bundle's permanent key. |
| `--member-key` | `string` | Yes | The member's permanent key. |
| `--workspace-id` | `string` | No | The workspace to resolve in. Optional for a caller with one workspace, and for a credential bound to one (a page's, a computer's); a caller in several names it. The caller must be a member. |
| `--track` | `string` | No | A track's key (production, pilot…): answer with the revision it serves. The caller must be on the track. |

---

### `athena capabilities`

#### `athena capabilities can` `[BETA]`

The side-effect-free can-result: allowed, needs approval or blocked, with every layer's decision and reason. With card_version, a stale card whose action no longer fits answers capability_changed and a fresh card.

`GET /api/v0/capabilities/assets/{asset_id}/can`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The asset id. |
| `--action` | `string` | Yes | Action name. |
| `--agent` | `string` | No | Whose broadcast: none (default), default, a managed agent id, collab_agent:<asset_id>, or toolkits:a,b to simulate an agent. |
| `--surface` | `string` | No | Surface key: cli (default; these routes' client), api, spaces, slack, sms, email, voice, ... |
| `--policies` | `string` | No | Simulated policies to overlay. |
| `--card-version` | `string` | No | The manifest_version of the card the caller acted from. |

#### `athena capabilities describe` `[BETA]`

L2: one action (inputs, effect, tools, full layered can-result) or one event.

`GET /api/v0/capabilities/assets/{asset_id}/describe`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The asset id. |
| `--action` | `string` | No | Action name. |
| `--event` | `string` | No | Event name. |
| `--agent` | `string` | No | Whose broadcast: none (default), default, a managed agent id, collab_agent:<asset_id>, or toolkits:a,b to simulate an agent. |
| `--surface` | `string` | No | Surface key: cli (default; these routes' client), api, spaces, slack, sms, email, voice, ... |
| `--policies` | `string` | No | Simulated policies to overlay. |

#### `athena capabilities do-action` `[BETA]`

Take one action the way its can-result names: re-check the card version (R17), check the action, and run it only when it is allowed through a tool, by the same admission as tools invoke. Blocked, needs_approval and capability_changed answers run nothing.

`POST /api/v0/capabilities/assets/{asset_id}/do`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The asset id. |
| `--surface` | `string` | No | cli (default) or api: do runs tools through the API tool surface, so the check is made for one of the surfaces it serves. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena capabilities get-context` `[BETA]`

The surface, sender and agent cards that open every context (R2).

`GET /api/v0/capabilities/context`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--agent` | `string` | No | Whose broadcast: none (default), default, a managed agent id, collab_agent:<asset_id>, or toolkits:a,b to simulate an agent. |
| `--surface` | `string` | No | Surface key: cli (default; these routes' client), api, spaces, slack, sms, email, voice, ... |
| `--policies` | `string` | No | Simulated policies to overlay. |

#### `athena capabilities get-contract` `[BETA]`

The normalized contract of what every asset type broadcasts, from the live registry.

`GET /api/v0/capabilities/contract`

#### `athena capabilities get-type-manifest` `[BETA]`

What one asset type broadcasts for an agent and a surface: the L1 card with placeholder identity, every action and event at L2, and the budget.

`GET /api/v0/capabilities/types/{asset_type}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-type` | `string` | Yes | Asset type value. |
| `--agent` | `string` | No | Whose broadcast: none (default), default, a managed agent id, collab_agent:<asset_id>, or toolkits:a,b to simulate an agent. |
| `--surface` | `string` | No | Surface key: cli (default; these routes' client), api, spaces, slack, sms, email, voice, ... |
| `--policies` | `string` | No | Simulated policies to overlay. |
| `--assumed-access` | `string` | No | Simulated sender access: view, edit, owner or staff. |

#### `athena capabilities list-agent-tools` `[BETA]`

One page of an agent's tools, filterable by effect class, toolkit and text; tools tied to one asset type stay on that type's card (R3).

`GET /api/v0/capabilities/agent-tools`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--agent` | `string` | No | Whose broadcast: none (default), default, a managed agent id, collab_agent:<asset_id>, or toolkits:a,b to simulate an agent. |
| `--cursor` | `string` | No | Opaque page cursor. |
| `--page-size` | `integer` | No | Tools per page. |
| `--effect` | `string` | No | read, write, share or destructive. |
| `--toolkit` | `string` | No | Toolkit id. |
| `--query` | `string` | No | Free-text filter. |
| `--include-asset-scoped` | `boolean` | No | Include tools tied to one asset type. |

#### `athena capabilities list-subscription-events` `[BETA]`

What one of the caller's subscriptions heard, oldest first and a page at a time: by default only the events queued and not yet delivered, the read an agent makes mid-run without ending its turn. VIEW on the asset is re-checked (403 access_lost); anyone else's subscription is 404.

`GET /api/v0/capabilities/subscriptions/{subscription_id}/events`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--subscription-id` | `string` | Yes | The subscription id. |
| `--pending` | `boolean` | No | Only events queued and not yet delivered (default). |
| `--cursor` | `string` | No | The next_cursor of the previous page. |

#### `athena capabilities list-subscriptions` `[BETA]`

The caller's own asset subscriptions, newest first and a page at a time (next_cursor): open ones, or every one with include_closed. Filtering by asset needs VIEW on it.

`GET /api/v0/capabilities/subscriptions`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | No | Only subscriptions on this asset (VIEW required). |
| `--include-closed` | `boolean` | No | Also list cancelled and expired subscriptions. |
| `--cursor` | `string` | No | The next_cursor of the previous page. |
| `--limit` | `integer` | No | Page size. |

#### `athena capabilities list-types` `[BETA]`

Every asset type's broadcast summary, the surfaces and the simulated policy presets.

`GET /api/v0/capabilities/types`

#### `athena capabilities read` `[BETA]`

The L1 card an asset broadcasts for you, an agent and a surface: status, access, actions by can-state (blocked as a count), events, the cite block with real anchor values, the skill pointer and expand hints.

`GET /api/v0/capabilities/assets/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The asset id. |
| `--agent` | `string` | No | Whose broadcast: none (default), default, a managed agent id, collab_agent:<asset_id>, or toolkits:a,b to simulate an agent. |
| `--surface` | `string` | No | Surface key: cli (default; these routes' client), api, spaces, slack, sms, email, voice, ... |
| `--policies` | `string` | No | Simulated policies to overlay. |
| `--include-blocked` | `boolean` | No | List blocked action names instead of a count. |
| `--resolve-anchors` | `boolean` | No | Read real sheet and slide ids into the cite block. |

#### `athena capabilities subscribe` `[BETA]`

Watch an asset for events its card offers. From inside an agent run a matching event continues that run's conversation (target thread); elsewhere events queue under the caller (target inbox). Bounded by a wake budget and an expiry. Refusals are 400/403/409 with detail.code; an identical open subscription is returned, not duplicated.

`POST /api/v0/capabilities/assets/{asset_id}/subscriptions`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena capabilities unsubscribe` `[BETA]`

Cancel one of the caller's subscriptions; one already closed is returned unchanged, anyone else's is 404.

`DELETE /api/v0/capabilities/subscriptions/{subscription_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--subscription-id` | `string` | Yes | The subscription id. |

---

### `athena collab-agents`

#### `athena collab-agents send-message` `[BETA]`

Submit a message to a collab agent through its Programmatic channel. The agent must have the channel explicitly enabled (programmaticEnabled) and must be shared with the caller. With wait=false (default) the submission is queued and the endpoint returns 202 immediately; the resulting session appears in Athena under the caller's account. With wait=true the request long-polls: the connection stays open while the agent runs and the final agent message is returned verbatim in the reply field — size client timeouts for multi-minute runs. Submissions from the same caller with the same clientThreadKey continue one conversation until 24 hours of inactivity.

`POST /api/v0/collab-agents/{asset_id}/messages`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Asset id of the collab agent to message |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena computer`

#### `athena computer create-ssh-access` `[BETA]`

Generate a time-limited SSH access token for a computer asset. Returns a full SSH command and token that can be used to connect to the computer's underlying VM and run commands. The computer must support SSH access. If it is stopped, this call starts it first and can take as long as `start_computer`; after an explicit Stop it returns 409 until you call `start_computer`. Use `get_status` to see whether the computer is ready.

`POST /api/v0/computer/{asset_id}/ssh-access`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena computer deploy-computer` `[BETA]`

Deploy a computer asset's running application to a shareable, persistent preview URL — the same action the Deploy button in the Olympus UI performs. Auto-starts the computer if it is stopped, validates that the requested port is reachable, records the deployment in the asset's metadata (so the UI stays in sync), and returns the Marathon preview URL for the exposed port. Call it with different ports to deploy multiple services from the same computer. Ports reserved by the computer runtime (such as the internal developer-agent port) are rejected with a 400 and can never be deployed. A 409 means the port cannot be exposed on this computer's runtime as currently booted (the detail explains how to proceed); a 502 means the runtime's port validation failed; a 503 means the deploy couldn't be checked, so nothing was recorded and it can be sent again. A credential a runtime holds is refused with a 403 where the port would be served beyond the workspace (a public or SSO computer, a port in raw proxy mode, a public custom domain that would serve the port, whether pinned to it or a legacy one with no port, which follows the deployed port, or a stored policy or custom domains this server can't read), unless its workspace's decision_authority.agent_widening setting admits its agent. For now a staff impersonation (dashboard or in-app) is refused there too, whatever that setting says, until the central staff-acts-for-customer verdict admits a verified staff impersonation.

`POST /api/v0/computer/{asset_id}/deploy`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena computer get-initialization` `[BETA]`

Read the existing computer's durable initialization progress after creation. Requires current workspace membership and asset VIEW access. This read never starts, wakes, retries, or extends an initialization. A null response means no durable attempt exists for this legacy computer; it does not mean setup succeeded. The attempt ID and deadline remain stable across reconnects.

`GET /api/v0/computer/{asset_id}/initialization`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena computer get-ssh-access` `[BETA]`

Return the SSH gateway host, port, username, and ready-made command for connecting to a computer with a registered SSH public key (see `add_ssh_key`). The username is the computer's asset id; the gateway authorizes the connection against your current edit permission on the computer and starts it if it is stopped. Unlike `create_ssh_access`, this mints nothing and never wakes the computer. `key_auth_enabled` is false where the environment's gateway accepts tokens only. Returns 409 when the computer's provider does not support SSH.

`GET /api/v0/computer/{asset_id}/ssh-access`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena computer get-status` `[BETA]`

Read an existing computer's live runtime state and whether it is ready, without starting, waking, or repairing it. Works for every computer, including those created before durable initialization (`get_initialization` reports creation-time progress only). Requires membership in the computer's workspace and VIEW access. This read does not count as activity, so polling it does not keep the computer awake.

**Waiting for a computer.** Call `start_computer`, then poll this endpoint every few seconds until `ready` is true; stop polling when `not_ready_reason` is `launcher_outdated`. `start_computer` waits for the computer, but a proxy in front of the API can end a long request (about 60 seconds on Athena's ingress) while the start continues on the server. The server waits up to 210 seconds by default for the computer's runtime to boot before it reports a failure, and Athena alerts its operators when the 90th percentile of starts goes above 3 minutes.

**Auto-stop.** A computer stops after its `auto_stop_minutes` of inactivity (60 minutes unless the computer or the deployment sets another value; 0 means it never stops on its own). Activity is work inside the computer — commands, terminal and SSH sessions, file operations — and requests to its deployed URLs. Status reads are not activity.

**The asset record's `status`.** The computer's `status` in `GET /assets/{asset_id}` records the last lifecycle change Athena recorded (create, Start, Stop); it is not a live read. It can read `running` while the computer is stopped, for example after an idle auto-stop, or `stopped` after something woke it. Use this endpoint for the live state.

Returns 403 when the caller is not a member of the computer's workspace, 409 while the computer is still being created or when its creation failed, 404 when the asset does not exist or its runtime is gone for good (stop polling), and 502 when the runtime could not be read (retry).

`GET /api/v0/computer/{asset_id}/status`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena computer list-ssh-access-tokens` `[BETA]`

List the unrevoked temporary SSH tokens YOU minted for this computer with `create_ssh_access` — each with its id, the token's last 4 characters, and its creation and expiry times. Tokens that expired in the last 15 minutes are included with `expired: true`, because a session opened before expiry can outlive it briefly. The token itself is never returned again after it is minted, and tokens other users minted are not listed. Requires edit access to the computer. Tokens minted before this listing existed are not listed; they expire on their own.

`GET /api/v0/computer/{asset_id}/ssh-access/tokens`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena computer revoke-ssh-access` `[BETA]`

Revoke a previously issued SSH access token for a computer asset. Use the token returned by create_ssh_access.

`DELETE /api/v0/computer/{asset_id}/ssh-access`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena computer revoke-ssh-access-token` `[BETA]`

Revoke a temporary SSH token you minted for this computer, by the id `list_ssh_access_tokens` returns. The token stops admitting connections and every open SSH session using it is disconnected. An expired token can still be revoked, which ends a session that outlived its expiry. Returns 404 for an id that is not one of your unrevoked tokens on this computer. Requires edit access to the computer.

`DELETE /api/v0/computer/{asset_id}/ssh-access/tokens/{token_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--token-id` | `string` | Yes |  |

#### `athena computer start-computer` `[BETA]`

Start a stopped computer's runtime and wait for it to come up — the same operation as the Start button in Athena. Idempotent for a running computer, and it clears an explicit stop. `state` is `started` once the runtime is up; the guest can need a few more seconds, so poll `get_status` until `ready` is true before you rely on commands or SSH. A proxy in front of the API can end this request after about 60 seconds while the start continues on the server; then poll `get_status`. Returns 409 when the computer's provider does not support lifecycle operations.

`POST /api/v0/computer/{asset_id}/start`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena computer stop-computer` `[BETA]`

Stop (suspend) a running computer's runtime — the same operation as the Stop button in Athena. The computer's files persist and it can be started again with `start_computer`. Returns 409 when the provider does not support lifecycle operations or when the stop was refused because the workspace could not be saved (the computer is left running; retry).

`POST /api/v0/computer/{asset_id}/stop`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

---

### `athena connectors`

#### `athena connectors import-item` `[BETA]`

Bring one file of a source in as a new Athena asset, filed in `folder_asset_id`. The file is downloaded inside Athena with the caller's own sign-in and is at most 100 MiB. The caller needs a connected account of their own for the source, and must be able to edit the folder. The new asset takes the sharing of where it is filed: whoever can open the Drive or the place the folder is in can open it. A SharePoint file is imported as the same protected copy Athena's own import makes: it cannot be shared person by person, moved or renamed afterwards, and a share made on the folder itself for one person is not copied onto it. OneDrive files cannot be imported yet (`import_not_supported`). Returns the new asset's id; no token or download link is returned.

`POST /api/v0/connectors/{catalog_asset_id}/items/import`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--catalog-asset-id` | `string` | Yes | The catalog of the source the file is in. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena connectors list-items` `[BETA]`

List one page of what a connected account or a source holds, read with the caller's own sign-in. Start from a connected account's catalog (the `catalogId` the React SDK's `useAthenaConnectors` gives for each account): its items are its sources (a OneDrive, SharePoint sites). List a source's `catalog_asset_id` for its libraries, folders and files, and pass `folder_id` to open a library or a folder. The caller needs a connected account of their own for the source: being able to see a colleague's catalog is answered 403 `connect_your_own`, and nothing is asked of the provider. Listings carry names and ids, never a token or a signed download link.

`GET /api/v0/connectors/{catalog_asset_id}/items`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--catalog-asset-id` | `string` | Yes | The catalog of a connected account, or of one of its sources. |
| `--folder-id` | `string` | No | The id of a library or a folder of the source to open. Omit for the top level. |
| `--page-token` | `string` | No | The next_page_token of the page before, for the next one. |

---

### `athena dashboards`

#### `athena dashboards discard-draft` `[BETA]`

Make the draft of a published dashboard what is published again. What it held is kept as a version first, so restoring that version undoes this. Nothing changes for viewers. Needs edit access.

`POST /api/v0/dashboards/{asset_id}/discard-draft`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The dashboard's asset id. |

#### `athena dashboards get` `[BETA]`

Read a dashboard: how it is laid out and what is on it, never the numbers it draws. Without `state` you get what you would see in Athena: the draft of a published dashboard when you may see it, and otherwise what everybody sees.

`GET /api/v0/dashboards/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The dashboard's asset id. |
| `--state` | `string` | No | `draft`: the draft of a published dashboard; 404 with the code `no_draft` when there is none that you can see. `published`: what viewers see; 409 when the dashboard shows people each change as it is saved. |

#### `athena dashboards get-version` `[BETA]`

Read a dashboard as it was in one of its versions, to look at it before restoring it. Answers the people `list_versions` answers.

`GET /api/v0/dashboards/{asset_id}/versions/{version_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The dashboard's asset id. |
| `--version-id` | `string` | Yes | A version of the dashboard, from its list of versions. |

#### `athena dashboards list-versions` `[BETA]`

List the versions kept of a dashboard, newest first: the ones people saved or published, the ones kept by themselves, and when one was restored. While a dashboard is published, only for people who can see its draft: its viewers have no versions in Athena either.

`GET /api/v0/dashboards/{asset_id}/versions`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The dashboard's asset id. |
| `--include-autosaves` | `boolean` | No | Whether to list the ones kept by themselves. |
| `--limit` | `integer` | No | The most to list. |

#### `athena dashboards publish` `[BETA]`

Publish a dashboard's draft: from now on everybody who views it sees this, and not each edit as it is saved. With `version_id`, publish an earlier version again instead. Only a signed-in person who can edit the dashboard, or whom it is shared with at Can publish: a key or an agent saves the draft, and never publishes it. The dashboard has to be in the `publish` lifecycle (`switch_to_draft_and_publish` otherwise). Where the workspace asks a second person, nothing is published (`publish_approval_required`), and the request is made in Athena.

`POST /api/v0/dashboards/{asset_id}/publish`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The dashboard's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena dashboards restore-version` `[BETA]`

Make a dashboard what it was in one of its versions. As it is now it is kept as a version first, so restoring that one undoes this. Of a published dashboard only the draft changes; any other changes for everybody at once. Every figure and semantic model the version adds must be one you can open. Needs edit access.

`POST /api/v0/dashboards/{asset_id}/versions/{version_id}/restore`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The dashboard's asset id. |
| `--version-id` | `string` | Yes | A version of the dashboard, from its list of versions. |

#### `athena dashboards save` `[BETA]`

Save a dashboard. A published dashboard's change goes to its draft, and viewers see it once a person publishes; any other's reaches everybody at once. Send the change with what it was made from: `read_state` and `read_definition`, as they were read. In a draft, what others changed beside it is kept, and a part they changed too refuses the save. Outside a draft, any change since refuses it. Every figure, semantic model and other asset the change adds must be one you can open. Needs edit access.

`PUT /api/v0/dashboards/{asset_id}/definition`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The dashboard's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena dashboards save-version` `[BETA]`

Keep the dashboard as it is now as a version, with a name. Of a published dashboard, that is its draft. Nothing changes for viewers. Needs edit access.

`POST /api/v0/dashboards/{asset_id}/versions`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The dashboard's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena dashboards set-lifecycle` `[BETA]`

Choose whether people see each change of a dashboard as it is saved (`in_place`) or what was last published (`publish`). Going to `in_place` is how a dashboard is unpublished: its draft, as it is now, reaches everybody who can view it. Its versions are kept either way. Tell the person what their viewers will see before you call it. Only a signed-in person who can edit the dashboard, or whom it is shared with at Can publish.

`PUT /api/v0/dashboards/{asset_id}/lifecycle`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The dashboard's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena databases`

#### `athena databases delete` `[BETA]`

Delete rows matching the filter conditions. Filter conditions are passed as query parameters using PostgREST syntax.

**Filter Syntax:**
- `?column=eq.value` - Equal
- `?column=neq.value` - Not equal
- `?column=gt.value` - Greater than
- `?column=gte.value` - Greater than or equal
- `?column=lt.value` - Less than
- `?column=lte.value` - Less than or equal
- `?column=like.*pattern*` - LIKE (case-sensitive)
- `?column=ilike.*pattern*` - ILIKE (case-insensitive)
- `?column=in.(a,b,c)` - IN list
- `?column=is.null` - IS NULL

**Safety:** Filters are required by default to prevent accidental bulk deletes. To delete all rows intentionally, pass `?force=true&expected_rows=<n>`, where `<n>` is how many rows the table has. The request runs only when that is the table's exact row count; otherwise it is refused, nothing changes, and the answer says how many rows it would have reached.

**Sending it again is up to you.** The SDKs do not repeat this request by themselves, because a change sent twice can be made twice. After a 429, or a 503 that says the database is starting, suspended or busy, wait for `Retry-After` and send it again. When the answer says it is not known whether it took effect, check the data before repeating it. (The TypeScript SDK up to 4.3.2373 does repeat it, after a 408, a 429 or a 5xx: pass `maxRetries: 0`.)

`DELETE /api/v0/databases/{asset_id}/data/{table_name}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--table-name` | `string` | Yes |  |
| `--force` | `boolean` | No | Set to true, with expected_rows, to delete all rows (both are required when no filters are provided) |
| `--expected-rows` | `string` | No | How many rows the table has. Only for a request with force=true and no filters, which runs only when this is the exact count |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena databases execute-sql` `[BETA]`

Execute a SQL statement against the database. SELECT queries return columns and rows. Non-SELECT statements (CREATE, INSERT, UPDATE, DELETE, ALTER, DROP, etc.) return execution statuses.

**Several statements in one request** run in order as one query, and the response is the last one's result alone. A transaction still open after the last statement is rolled back, so what ran in it is not kept: send `COMMIT` in the same request to keep it. The response's `notes` says both.

**Sending it again is up to you.** The SDKs do not repeat this request by themselves, because a change sent twice can be made twice. After a 429, or a 503 that says the database is starting, suspended or busy, wait for `Retry-After` and send it again. When the answer says it is not known whether it took effect, check the data before repeating it. (The TypeScript SDK up to 4.3.2373 does repeat it, after a 408, a 429 or a 5xx: pass `maxRetries: 0`.)

`POST /api/v0/databases/{asset_id}/sql`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena databases get-settings` `[BETA]`

Read the database's auto-suspend window, the same setting as auto-suspend in the database's Settings in Athena. Reading never wakes the database.

A database suspends (scales to zero) after `suspend_timeout_seconds` without activity; `GET`/`PATCH /databases/{asset_id}/settings` read and set that window, and 0 keeps it running. Reading the compute status or the settings never wakes a suspended database. Two things do: `POST /databases/{asset_id}/wake`, which answers at once while the compute starts, or any request that runs SQL on it, such as `POST /databases/{asset_id}/sql`, which waits for the compute up to 120 seconds; if the compute is still starting then, the answer is 503 with `Retry-After` and the statement did not run. A cold start usually takes 30 seconds to 2 minutes.

`GET /api/v0/databases/{asset_id}/settings`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena databases get-status` `[BETA]`

Check if a database is running, suspended, or starting up. Poll this endpoint to determine when a serverless database is ready.

**Status Values:**
- `running` - Database is active and accepting connections
- `suspended` - Database is suspended (scale-to-zero). It wakes on `POST /databases/{asset_id}/wake` or on the first SQL request. When `reason` is `ComputeUnschedulable`, no node could host its compute size: waking it only restarts the same wait
- `starting` - Database is waking up, or its compute is being recreated
- `creating` - Database is being created; it has no compute yet
- `failed` - Database failed to start, or its creation failed (`message` says which)
- `unknown` - Status could not be determined (the control plane did not answer); retry

A database suspends (scales to zero) after `suspend_timeout_seconds` without activity; `GET`/`PATCH /databases/{asset_id}/settings` read and set that window, and 0 keeps it running. Reading the compute status or the settings never wakes a suspended database. Two things do: `POST /databases/{asset_id}/wake`, which answers at once while the compute starts, or any request that runs SQL on it, such as `POST /databases/{asset_id}/sql`, which waits for the compute up to 120 seconds; if the compute is still starting then, the answer is 503 with `Retry-After` and the statement did not run. A cold start usually takes 30 seconds to 2 minutes.

`GET /api/v0/databases/{asset_id}/compute-status`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena databases get-table-schema` `[BETA]`

Get the schema for a specific table, including column names, types, nullability, and default values. Useful for agent tooling and dynamic form generation.

`GET /api/v0/databases/{asset_id}/schema/{table_name}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--table-name` | `string` | Yes |  |

#### `athena databases insert` `[BETA]`

Insert one or more rows into a table.

**Sending it again is up to you.** The SDKs do not repeat this request by themselves, because a change sent twice can be made twice. After a 429, or a 503 that says the database is starting, suspended or busy, wait for `Retry-After` and send it again. When the answer says it is not known whether it took effect, check the data before repeating it. (The TypeScript SDK up to 4.3.2373 does repeat it, after a 408, a 429 or a 5xx: pass `maxRetries: 0`.)

`POST /api/v0/databases/{asset_id}/data/{table_name}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--table-name` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena databases list-tables` `[BETA]`

Get a list of all tables in the database with optional row counts.

`GET /api/v0/databases/{asset_id}/data`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena databases select` `[BETA]`

Query rows from a table in the database. Supports filtering, ordering, and pagination using PostgREST-style query parameters.

**Filter Syntax:**
- `?column=eq.value` - Equal
- `?column=neq.value` - Not equal
- `?column=gt.value` - Greater than
- `?column=gte.value` - Greater than or equal
- `?column=lt.value` - Less than
- `?column=lte.value` - Less than or equal
- `?column=like.*pattern*` - LIKE (case-sensitive)
- `?column=ilike.*pattern*` - ILIKE (case-insensitive)
- `?column=in.(a,b,c)` - IN list
- `?column=is.null` - IS NULL

`GET /api/v0/databases/{asset_id}/data/{table_name}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--table-name` | `string` | Yes |  |
| `--select` | `string` | No | Columns to return (comma-separated, e.g., 'id,name,email') |
| `--order` | `string` | No | Order by clause (e.g., 'created_at.desc', 'name.asc') |
| `--limit` | `integer` | No | Maximum number of rows to return |
| `--offset` | `integer` | No | Number of rows to skip |

#### `athena databases update` `[BETA]`

Update rows matching the filter conditions. Filter conditions are passed as query parameters using PostgREST syntax.

**Filter Syntax:**
- `?column=eq.value` - Equal
- `?column=neq.value` - Not equal
- `?column=gt.value` - Greater than
- `?column=gte.value` - Greater than or equal
- `?column=lt.value` - Less than
- `?column=lte.value` - Less than or equal
- `?column=like.*pattern*` - LIKE (case-sensitive)
- `?column=ilike.*pattern*` - ILIKE (case-insensitive)
- `?column=in.(a,b,c)` - IN list
- `?column=is.null` - IS NULL

**Safety:** Filters are required by default to prevent accidental bulk updates. To update all rows intentionally, pass `?force=true&expected_rows=<n>`, where `<n>` is how many rows the table has. The request runs only when that is the table's exact row count; otherwise it is refused, nothing changes, and the answer says how many rows it would have reached.

**Sending it again is up to you.** The SDKs do not repeat this request by themselves, because a change sent twice can be made twice. After a 429, or a 503 that says the database is starting, suspended or busy, wait for `Retry-After` and send it again. When the answer says it is not known whether it took effect, check the data before repeating it. (The TypeScript SDK up to 4.3.2373 does repeat it, after a 408, a 429 or a 5xx: pass `maxRetries: 0`.)

`PATCH /api/v0/databases/{asset_id}/data/{table_name}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--table-name` | `string` | Yes |  |
| `--force` | `boolean` | No | Set to true, with expected_rows, to update all rows (both are required when no filters are provided) |
| `--expected-rows` | `string` | No | How many rows the table has. Only for a request with force=true and no filters, which runs only when this is the exact count |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena databases update-settings` `[BETA]`

Set the database's auto-suspend window: 0 keeps the database running (it never suspends, and keeps using compute capacity), otherwise 60 to 86400 seconds. The same setting, values and edit-access rule as auto-suspend in the database's Settings in Athena; the change applies at once and does not restart or wake the database.

A database suspends (scales to zero) after `suspend_timeout_seconds` without activity; `GET`/`PATCH /databases/{asset_id}/settings` read and set that window, and 0 keeps it running. Reading the compute status or the settings never wakes a suspended database. Two things do: `POST /databases/{asset_id}/wake`, which answers at once while the compute starts, or any request that runs SQL on it, such as `POST /databases/{asset_id}/sql`, which waits for the compute up to 120 seconds; if the compute is still starting then, the answer is 503 with `Retry-After` and the statement did not run. A cold start usually takes 30 seconds to 2 minutes.

`PATCH /api/v0/databases/{asset_id}/settings`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena databases wake` `[BETA]`

Start a suspended database's compute and answer at once, without waiting for it to run. Poll `GET /databases/{asset_id}/compute-status` until it reports `running`. Waking a running database resets its idle clock and answers 200 with `running`, so it is safe to call before every batch of work. The same action as Resume Database in Athena; it needs edit access to the database.

A database suspends (scales to zero) after `suspend_timeout_seconds` without activity; `GET`/`PATCH /databases/{asset_id}/settings` read and set that window, and 0 keeps it running. Reading the compute status or the settings never wakes a suspended database. Two things do: `POST /databases/{asset_id}/wake`, which answers at once while the compute starts, or any request that runs SQL on it, such as `POST /databases/{asset_id}/sql`, which waits for the compute up to 120 seconds; if the compute is still starting then, the answer is 503 with `Retry-After` and the statement did not run. A cold start usually takes 30 seconds to 2 minutes.

`POST /api/v0/databases/{asset_id}/wake`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

---

### `athena events`

#### `athena events list-catalogue` `[BETA]`

Every event type the platform publishes, ordered by type: its stream category, canonical producer, description, the JSON Schema of its payload (null while it has none) and whether it is published through the transactional outbox — the types an automation's `event` trigger and `wait_for_event` step may name. Deploy-static metadata identical for every caller; it changes only with a release. Gate: the Automations gate (a 403 whose detail.reason is not_provisioned, not_permitted or workspace_not_enrolled).

`GET /api/v0/events/catalogue`

#### `athena events replay` `[BETA]`

Replay a window of the event audit log (at most 31 days, at most 500 events per call, paged with next_cursor) against one automation. `shadow` (the default) evaluates each event against the automation's triggers — its current draft compiled in memory (`source: draft`, the default) or its published rows — and compares the verdict with the trigger executions the engine recorded; nothing is written. `live` (`source: published` only) re-sends each would-fire event as a copy that fires this automation's rules and no other, starting its runs; a copy already sent for the same published version is not sent again. The report carries ids and verdicts, never payloads. Gates: the Automations gate (staff, enrolled workspace), then VIEW on the automation; `live` also needs EDIT.

`POST /api/v0/events/replay`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena favorites`

#### `athena favorites add` `[BETA]`

Make an asset the caller can open one of their favorites, here and in Athena. Only they see the mark, and the asset itself doesn't change. Adding one that already is a favorite changes nothing.

`PUT /api/v0/me/favorites/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The asset's id. |

#### `athena favorites remove` `[BETA]`

Take an asset out of the caller's favorites, here and in Athena. Only their own mark comes off. It works for an asset that is no longer shared with them, and changes nothing for one that is not a favorite.

`DELETE /api/v0/me/favorites/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The asset's id. |

---

### `athena grids`

#### `athena grids clear-answer` `[BETA]`

Take a person's own answer off a cell, so what was found shows again. What was found is never deleted. Needs edit access.

`DELETE /api/v0/grids/{asset_id}/rows/{row_id}/answers/{question_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--row-id` | `string` | Yes | A row's id. |
| `--question-id` | `string` | Yes | A criterion's or a column's id. |

#### `athena grids get` `[BETA]`

Read what a Grid looks for, the criteria it checks each row against, its columns, how many rows it holds and its latest runs. Its rows are read with `query_rows`.

`GET /api/v0/grids/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |

#### `athena grids get-row` `[BETA]`

Read one row whole: what the search service knows of it, and each answer with why it says so, the pages it is from, and what was found beneath a person's own.

`GET /api/v0/grids/{asset_id}/rows/{row_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--row-id` | `string` | Yes | A row's id. |

#### `athena grids get-run` `[BETA]`

Read how a run is going, or how it ended and what it cost.

`GET /api/v0/grids/{asset_id}/runs/{run_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--run-id` | `string` | Yes | A run's id. |

#### `athena grids list-answer-history` `[BETA]`

List what a cell said before, newest first: each answer a run or a person replaced, with who or what wrote it.

`GET /api/v0/grids/{asset_id}/rows/{row_id}/answers/{question_id}/history`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--row-id` | `string` | Yes | A row's id. |
| `--question-id` | `string` | Yes | A criterion's or a column's id. |

#### `athena grids list-changes` `[BETA]`

Read what changed in a Grid's rows, answers and runs after a change you have seen, to keep a page current while a run works. What the Grid asks is not in it.

`GET /api/v0/grids/{asset_id}/changes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--since` | `integer` | Yes | The `change` you last read. |

#### `athena grids list-runs` `[BETA]`

List the runs of a Grid, newest first, with what each one cost.

`GET /api/v0/grids/{asset_id}/runs`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--limit` | `integer` | No | The most to list. |

#### `athena grids query-rows` `[BETA]`

Read a page of a Grid's rows with their answers: all of them, or those that match, fit filters or hold some words, in the order you ask for. Why an answer says what it says, and its sources, come with `get_row`.

`POST /api/v0/grids/{asset_id}/rows/query`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena grids quote-run` `[BETA]`

Ask what a run would do and cost, about and at most. Nothing is asked of the web and nothing is spent.

`POST /api/v0/grids/{asset_id}/runs/quote`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena grids remove-rows` `[BETA]`

Take rows out of a Grid. They are kept: no run finds them again, and `restore_rows` puts them back where they were. Needs edit access.

`POST /api/v0/grids/{asset_id}/rows/remove`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena grids restore-rows` `[BETA]`

Put back rows a person took out of a Grid, where they were and with their answers. Needs edit access.

`POST /api/v0/grids/{asset_id}/rows/restore`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena grids set-answer` `[BETA]`

Write your own answer in a cell, or your own verdict on a criterion. It shows from now on and no run writes over it. What was found stays beneath it. Needs edit access.

`PUT /api/v0/grids/{asset_id}/rows/{row_id}/answers/{question_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--row-id` | `string` | Yes | A row's id. |
| `--question-id` | `string` | Yes | A criterion's or a column's id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena grids start-run` `[BETA]`

Start a run: look for new rows on the web, or answer for rows the Grid has. It spends money, never more than the `most_usd` you send. It works on its own: rows and answers appear in the Grid as they come (`list_changes`). Needs edit access and a membership of the Grid's workspace.

`POST /api/v0/grids/{asset_id}/runs`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena grids stop-run` `[BETA]`

Stop a run. It ends within a few seconds, and what it found stays. What it has asked by then is paid for. Needs edit access.

`POST /api/v0/grids/{asset_id}/runs/{run_id}/stop`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--run-id` | `string` | Yes | A run's id. |

#### `athena grids update` `[BETA]`

Change what a Grid looks for, its criteria and its columns. What you leave out stays as it is, so two people can change two columns at once. Nothing is asked of the web: start a run for that. Answers to an earlier wording stay, each with the `wording_id` it answered. Needs edit access.

`PATCH /api/v0/grids/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The Grid's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena history`

#### `athena history audit-trail` `[BETA]`

Values need edit access; export long windows in pieces.

`POST /api/v0/tools/history/audit-trail`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena history compare` `[BETA]`

Comparing against a saved version or the asset as it was at a time needs edit access; the published version and two current assets compare with view access. `--original previous` answers what changed in a version and who changed it: with view access, a published version against the one published before it; a draft version needs edit access or a share that lets you view drafts.

`POST /api/v0/tools/history/compare`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena history info` `[BETA]`

Answers, for you: where an edit lands (the asset as it is now, a draft behind a published version, tracked changes), what readers get, how many versions are saved, when history starts and the last change. With view access on a published asset it answers for its published versions, and `commands` lists what you can run on them.

`POST /api/v0/tools/history/info`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena history inspect` `[BETA]`

Read-only; it lists findings and changes nothing.

`POST /api/v0/tools/history/inspect`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena history list` `[BETA]`

View access shows who, what kind and where; edit access adds the values. A filtered list says how far back it looked. A reader of a published asset gets its published versions; `history compare --original previous` then shows what changed in one and who changed it.

`POST /api/v0/tools/history/list`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena history open` `[BETA]`

A saved version or a moment in time needs edit access; the published version opens with view access.

`POST /api/v0/tools/history/open`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena history read-asset-author` `[BETA]`

Any viewer gets who wrote a Notepad's or Document's text and a deck's shapes. A sheet's cells, and a deck's text split by who wrote each character, are read off past values and need edit access, as in the Attribution tab. Read the values themselves with read_asset and the same request.

`POST /api/v0/tools/history/read-asset-author`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena history save-version` `[BETA]`

Needs edit access. A saved version never changes.

`POST /api/v0/tools/history/save-version`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena history show-changes` `[BETA]`

Before and after values need edit access; with view access you see who changed what and where, and when.

`POST /api/v0/tools/history/show-changes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena history suggestions` `[BETA]`

Each suggestion shows its author; `yours` marks the ones you can withdraw.

`POST /api/v0/tools/history/suggestions`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena history undo-changes` `[BETA]`

Needs edit access. Athena's edits are undone one conversation at a time. To take back someone else's changes, ask them or restore a saved version.

`POST /api/v0/tools/history/undo-changes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena history versions` `[BETA]`

Each version has an id to open, compare, restore or cite (asset_…@<id>). A reader of a published asset passes a published version's id as `history compare --original previous --revised <id>` to see what changed in it since the one published before it, and who changed it.

`POST /api/v0/tools/history/versions`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena history withdraw-suggestion` `[BETA]`

Needs edit access. A change counts as yours only when the document's history shows Athena wrote it for you; a change that only carries your name is left for a person to reject in the Review pane. A deck's suggestion is dismissed by a person in its review bar.

`POST /api/v0/tools/history/withdraw-suggestion`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena lakehouse-namespaces`

#### `athena lakehouse-namespaces execute-sql` `[BETA]`

Run one SELECT over a lakehouse namespace you can view, as yourself, and get its columns and rows. The namespace must be shared with you (VIEW on the namespace asset, in your current workspace), and the statement may read only that namespace's tables: a table of any other namespace is refused (403). The statement is one SELECT in StarRocks SQL (WITH … SELECT and UNION, INTERSECT or EXCEPT of SELECTs included); anything else is refused (403): a write or schema change, SHOW, DESCRIBE, EXPLAIN, or more than one statement. A statement written in Databricks SQL runs with `"dialect": "databricks"`: it is translated to StarRocks SQL, every check above reads the translation, and `executed_sql` in the answer is the text that ran. A part with no faithful translation is refused (400) by name, with what to write instead. An error Databricks would raise for a value (a division by zero, a text that is no number) is NULL here. The engine returns at most 2,000 rows for one statement (`truncated` says when more matched) and cancels a statement after 60 s. The public edge closes a connection that has waited about as long, so a statement that runs that long usually ends in a closed connection rather than an answer: keep statements well under a minute. The same read Athena's SQL workbench runs, except that a member's SharePoint projection is not read here. It is a person's read: their session or API key, or staff acting as them. A credential held by a computer, a preview or an agent's session, and a person's key sent from an agent's session, is refused (403).

`POST /api/v0/lakehouse-namespaces/{asset_id}/sql`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena mcp-servers`

#### `athena mcp-servers list` `[BETA]`

The MCP servers Athena offers one workspace, and whether the caller has signed in to each. How a server is reached is never part of it. Servers an agent or a person added themselves are not listed.

`GET /api/v0/mcp-servers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes | The workspace whose servers to list; the caller must be a member. |

---

### `athena meetings`

#### `athena meetings clip` `[BETA]`

Cut the range [start, end) seconds out of a meeting's video recording, a voice memo, or a video/audio asset and stream it back: H.264/AAC MP4 for video, AAC audio (audio/mp4) for audio. The clip is not saved as an asset. Ranges are limited to 10 minutes.

`GET /api/v0/meetings/{asset_id}/clip`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Meeting, voice memo, or video/audio asset to clip |
| `--start` | `number` | Yes | Clip start, in seconds |
| `--end` | `number` | Yes | Clip end, in seconds |
| `--media` | `string` | No | 'video' (MP4) or 'audio' (M4A); defaults to video for meetings and video assets, audio for voice memos and audio assets |

#### `athena meetings download` `[BETA]`

Download a meeting artifact. By default streams a ZIP archive containing metadata.json plus every available artifact (video recording, raw transcript, formatted transcript, chat). Pass the artifact parameter to download a single artifact instead. Works for every meeting, whether its artifacts are stored on the meeting itself (meetings captured since September 2026, whose artifact asset IDs are null) or as separate child assets. Also accepts a voice memo asset ID with artifact=recording, which streams the memo's recorded audio (for example audio/webm).

`GET /api/v0/meetings/{asset_id}/download`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the meeting asset to download |
| `--artifact` | `zip | recording | transcript | formatted_transcript | chat` | No | Which artifact to download: 'zip' (full export), 'recording', 'transcript', 'formatted_transcript', or 'chat'. A voice memo supports only 'recording' (its audio). |

#### `athena meetings get` `[BETA]`

Retrieve a single meeting by its asset ID, including status, AI summary, participants, and the asset IDs of its downloadable artifacts (recording, transcripts, chat). Meetings captured since September 2026 store their artifacts on the meeting itself, so those IDs are null for them; use the download endpoint, which serves both shapes.

`GET /api/v0/meetings/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the meeting asset to retrieve |

#### `athena meetings list` `[BETA]`

Retrieve a paginated list of meetings with optional keyword search (across title, AI summary, and cached transcript text), participant email filtering, attendee domain filtering, date range filtering, and sorting.

`GET /api/v0/meetings`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--query` | `string` | No | Keyword to search across meeting title, AI summary, and cached transcript text |
| `--participant-emails` | `string` | No | Participant email(s) to filter by. Repeat the parameter or pass a comma-separated list. |
| `--participant-match` | `any | all` | No | Whether a meeting must include any or all of the given participant emails |
| `--participant-domains` | `string` | No | Attendee email domain(s) to filter by (e.g. 'acme.com'). Repeat the parameter or pass a comma-separated list. |
| `--domain-match` | `any | all` | No | Whether a meeting must include attendees from any or all of the given domains |
| `--created-after` | `string` | No | Only include meetings created at or after this ISO 8601 timestamp |
| `--created-before` | `string` | No | Only include meetings created at or before this ISO 8601 timestamp |
| `--sort-by` | `created_at | updated_at | title` | No | Field to sort by |
| `--sort-direction` | `asc | desc` | No | Sort direction |
| `--limit` | `integer` | No | Maximum number of meetings to return per page (1-500) |
| `--offset` | `integer` | No | Number of meetings to skip for pagination |

---

### `athena notebooks`

#### `athena notebooks create-kernel-ticket` `[BETA]`

A ticket for one live connection to the notebook's kernel, the way to run cells. Open the WebSocket `/api/v0/notebooks/{asset_id}/kernel/socket` on this API's host within a minute, from the same page, offering the subprotocols `v1.kernel.websocket.jupyter.org`, `bearer` and the ticket, in that order. It then carries Jupyter's kernel messages both ways. `?session_id=` names the connection: one opened again under the same name is sent what the kernel said while nobody was connected. The connection is closed with 4403 when the person may no longer run the notebook, 4409 when the machine stops, and 1013 when to try again: ask for a new ticket each time. The machine must be on; this never starts it.

`POST /api/v0/notebooks/{asset_id}/kernel/ticket`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena notebooks get-machine` `[BETA]`

Whether the machine a notebook runs on is on, its size, and what its kernel is doing. A notebook has one machine and one kernel, shared by everyone who runs it, in Athena or in an application. Reading this never starts the machine and never keeps it awake: it stops by itself after 30 minutes without use.

`GET /api/v0/notebooks/{asset_id}/machine`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena notebooks get-machine-size` `[BETA]`

The size the notebook's machine starts at, and the sizes this person may pick. The size a running machine has is in the machine's own answer, and can differ until it next starts.

`GET /api/v0/notebooks/{asset_id}/machine/size`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena notebooks interrupt-kernel` `[BETA]`

Stop what the notebook's kernel is running now, whoever started it. Variables stay. With no kernel running it changes nothing.

`POST /api/v0/notebooks/{asset_id}/kernel/interrupt`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena notebooks restart-kernel` `[BETA]`

Restart the notebook's kernel, which everyone who runs the notebook shares: what is running ends and every variable is gone. The machine, the cells and their outputs stay.

`POST /api/v0/notebooks/{asset_id}/kernel/restart`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena notebooks set-machine-size` `[BETA]`

Pick the size the notebook's machine starts at, for everyone who runs it, or null for the default. A running machine keeps its size until it next starts. The person must be a member of the notebook's workspace. When the size can't be given at the start, the notebook starts at the default and `size_notice` says so.

`PUT /api/v0/notebooks/{asset_id}/machine/size`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena notebooks start-machine` `[BETA]`

Start the machine a notebook runs on, at the size picked for it, or join the one already running. Answers once the kernel is there, which takes a few seconds, and up to a few minutes when no machine is ready. A machine started in Athena is left as it is and can't be joined: the answer then has `can_join` false and says why. A machine started here signs in to Athena with a key of its own that lasts eight hours and reaches this workspace alone, whoever runs code on it.

`POST /api/v0/notebooks/{asset_id}/machine/start`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena notebooks stop-machine` `[BETA]`

Stop the machine a notebook runs on, wherever it was started. It ends for everyone who has the notebook open, and what its variables held is gone; its cells and outputs stay. Ask the person first when somebody else may be using it. Stopping one that is off changes nothing.

`POST /api/v0/notebooks/{asset_id}/machine/stop`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

---

### `athena presentation`

#### `athena presentation create` `[BETA]`

Create a new PowerPoint deck in PPTX Studio. Returns the asset ID for the new presentation. Use this to start a new presentation before adding content. Pass template_asset_id to seed the deck from any ready PPTX Studio deck or uploaded .pptx/.potx file; if the template cannot be applied, no deck is created and the error says why. A presentation created from a template holds every slide of the template; remove the ones you do not want in execute_presentation_code with ``prs.slides.keep_only([...], allow_bulk_delete=True)`` (or ``delete_slides`` / ``delete`` with the same flag).

`POST /api/v0/tools/presentation/create`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena presentation render` `[BETA]`

Capture a screenshot of a specific slide from a PPTX Studio deck. Returns the screenshot as an image that can be viewed inline. Use this to inspect the visual appearance of slides during presentation editing.

`POST /api/v0/tools/presentation/render`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena pull-requests`

#### `athena pull-requests add-comment` `[BETA]`

Add a comment to a pull request's conversation, on GitHub, as the person. Sent once: after github_unconfirmed, read the comments before sending it again. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.

`POST /api/v0/connectors/{catalog_asset_id}/pull-requests/{number}/comments`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--number` | `integer` | Yes | The pull request's number. |
| `--catalog-asset-id` | `string` | Yes | The GitHub catalog of the repository. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena pull-requests get` `[BETA]`

A pull request itself: its description, state, branches, size, labels, requested reviewers and submitted reviews, at most 100 of each of the last three. Its commits, files, checks, comments and review threads are lists of their own. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.

`GET /api/v0/connectors/{catalog_asset_id}/pull-requests/{number}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--number` | `integer` | Yes | The pull request's number. |
| `--catalog-asset-id` | `string` | Yes | The GitHub catalog of the repository. |

#### `athena pull-requests list-checks` `[BETA]`

One page of the checks on a pull request's newest commit, by name: check runs, and the commit statuses older integrations post, in one shape. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.

`GET /api/v0/connectors/{catalog_asset_id}/pull-requests/{number}/checks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--number` | `integer` | Yes | The pull request's number. |
| `--catalog-asset-id` | `string` | Yes | The GitHub catalog of the repository. |
| `--limit` | `integer` | No | How many checks. |
| `--page-token` | `string` | No | The next_page_token of the page before, for the next one. |

#### `athena pull-requests list-comments` `[BETA]`

One page of the comments in a pull request's conversation, oldest first. Comments on the code are in its review threads. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.

`GET /api/v0/connectors/{catalog_asset_id}/pull-requests/{number}/comments`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--number` | `integer` | Yes | The pull request's number. |
| `--catalog-asset-id` | `string` | Yes | The GitHub catalog of the repository. |
| `--limit` | `integer` | No | How many comments. |
| `--page-token` | `string` | No | The next_page_token of the page before, for the next one. |

#### `athena pull-requests list-commits` `[BETA]`

One page of a pull request's commits, oldest first, each with what its checks come to. GitHub lists at most 250 of them. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.

`GET /api/v0/connectors/{catalog_asset_id}/pull-requests/{number}/commits`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--number` | `integer` | Yes | The pull request's number. |
| `--catalog-asset-id` | `string` | Yes | The GitHub catalog of the repository. |
| `--limit` | `integer` | No | How many commits. |
| `--page-token` | `string` | No | The next_page_token of the page before, for the next one. |

#### `athena pull-requests list-files` `[BETA]`

One page of the files a pull request changes, each with its change as a unified diff. GitHub lists at most 3,000 files. A patch is cut at 100,000 characters, and a page holds 1,000,000 of them in all. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.

`GET /api/v0/connectors/{catalog_asset_id}/pull-requests/{number}/files`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--number` | `integer` | Yes | The pull request's number. |
| `--catalog-asset-id` | `string` | Yes | The GitHub catalog of the repository. |
| `--limit` | `integer` | No | How many files. |
| `--page-token` | `string` | No | The next_page_token of the page before, for the next one. |

#### `athena pull-requests list-repositories` `[BETA]`

One page of the repositories the signed-in person connected in a workspace with their own GitHub account, by name and then by id, each with whether they turned on **Pull requests in apps** for it. A repository on the workspace's shared connection is not listed: nothing there acts as them. When one is renamed, connected or disconnected between two pages, the page token is refused (invalid_page_token) rather than a row skipped: start again from the first page. The person must be signed in to Athena: an API key is refused.

`GET /api/v0/connectors/github-repositories`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes | The workspace of the repositories. |
| `--limit` | `integer` | No | How many repositories. |
| `--page-token` | `string` | No | The next_page_token of the page before, for the next one. |

#### `athena pull-requests list-review-threads` `[BETA]`

One page of a pull request's review threads, resolved ones included, each with the place it is on and its first 50 comments. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.

`GET /api/v0/connectors/{catalog_asset_id}/pull-requests/{number}/review-threads`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--number` | `integer` | Yes | The pull request's number. |
| `--catalog-asset-id` | `string` | Yes | The GitHub catalog of the repository. |
| `--limit` | `integer` | No | How many threads. |
| `--page-token` | `string` | No | The next_page_token of the page before, for the next one. |

#### `athena pull-requests mark-ready-for-review` `[BETA]`

Take a pull request out of draft, on GitHub, as the person. GitHub then asks its reviewers. One that is no draft stays as it is. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.

`POST /api/v0/connectors/{catalog_asset_id}/pull-requests/{number}/ready-for-review`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--number` | `integer` | Yes | The pull request's number. |
| `--catalog-asset-id` | `string` | Yes | The GitHub catalog of the repository. |

#### `athena pull-requests reply-to-review-thread` `[BETA]`

Answer a review thread of this pull request, on GitHub, as the person. The reply is published at once. Sent once: after github_unconfirmed, read the thread before sending it again. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.

`POST /api/v0/connectors/{catalog_asset_id}/pull-requests/{number}/review-threads/{thread_id}/replies`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--number` | `integer` | Yes | The pull request's number. |
| `--thread-id` | `string` | Yes | The review thread's id, as the listing gave it. |
| `--catalog-asset-id` | `string` | Yes | The GitHub catalog of the repository. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena pull-requests resolve-review-thread` `[BETA]`

Resolve a review thread of this pull request, on GitHub, as the person. One that is resolved stays as it is. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.

`POST /api/v0/connectors/{catalog_asset_id}/pull-requests/{number}/review-threads/{thread_id}/resolve`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--number` | `integer` | Yes | The pull request's number. |
| `--thread-id` | `string` | Yes | The review thread's id, as the listing gave it. |
| `--catalog-asset-id` | `string` | Yes | The GitHub catalog of the repository. |

#### `athena pull-requests submit-review` `[BETA]`

Submit a review of a pull request, on GitHub, as the person: approve it, request changes or comment. Name the head_sha they read so that nobody approves commits they have not seen. A review here has no comments on lines. It never merges the pull request, though an approval can let GitHub's own auto-merge go on. Sent once: after github_unconfirmed, look at the pull request before sending it again. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.

`POST /api/v0/connectors/{catalog_asset_id}/pull-requests/{number}/reviews`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--number` | `integer` | Yes | The pull request's number. |
| `--catalog-asset-id` | `string` | Yes | The GitHub catalog of the repository. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena pull-requests unresolve-review-thread` `[BETA]`

Open a resolved review thread of this pull request again, on GitHub, as the person. One that is open stays as it is. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.

`POST /api/v0/connectors/{catalog_asset_id}/pull-requests/{number}/review-threads/{thread_id}/unresolve`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--number` | `integer` | Yes | The pull request's number. |
| `--thread-id` | `string` | Yes | The review thread's id, as the listing gave it. |
| `--catalog-asset-id` | `string` | Yes | The GitHub catalog of the repository. |

---

### `athena query`

#### `athena query execute-snippet` `[BETA]`

Get the result of an SQL query over given assets.

`GET /api/v0/query/sql/snippet/execute`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--snippet-asset-id` | `string` | Yes |  |

---

### `athena recents`

#### `athena recents list` `[BETA]`

The assets the signed-in person opened last in one workspace, in Athena or in an app that records opens, the latest first. Only their own opens, and only assets they can still open: one that was archived or is no longer shared with them is left out. Nobody can read another person's opens, and an API key can't read its owner's.

`GET /api/v0/me/recents`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | No | The workspace whose assets to list. Left out, the one the person has selected in Athena. |
| `--limit` | `integer` | No | How many assets to return. |

#### `athena recents record` `[BETA]`

Record that the signed-in person opened an asset, so it comes first in their recently opened list, here and in Athena. Call it when your app shows them the asset. Only they see that list; admins see a view of the asset in its activity log, as when it is opened in Athena. The asset itself doesn't change.

`POST /api/v0/me/recents/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The asset the person opened. |

---

### `athena scripts`

#### `athena scripts create` `[BETA]`

Create a script asset — code that runs with no model — in the caller's workspace (or the given one), optionally inside a folder and seeded with its source. The contract (language, entrypoint, args schema, timeout) starts at the language's defaults. Scripts are open to Athena staff only for now, in a workspace enrolled in Automations where they are provisioned: a denial is a 403 whose detail.reason is not_provisioned, not_permitted, workspace_not_enrolled or staff_only.

`POST /api/v0/scripts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena scripts get-run` `[BETA]`

Read one run of a script: status, exit code, timing, and — for the person who started it, or, for a run an automation's step started, someone who may read that step's output on the automation's run — its output and error message.

`GET /api/v0/scripts/runs/{run_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--run-id` | `string` | Yes | Unique identifier of the run |

#### `athena scripts get-run-logs` `[BETA]`

What a run printed — its stdout and stderr tails, as stored when it settled, up to 1 MiB together; empty streams when it printed nothing or has not settled. Only for the person who started the run, or, for a run an automation's step started, someone who may read that step's output on the automation's run: anyone else is 403 with detail.code = SCRIPT_RUN_DETAILS_FORBIDDEN.

`GET /api/v0/scripts/runs/{run_id}/logs`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--run-id` | `string` | Yes | Unique identifier of the run |

#### `athena scripts get-run-output` `[BETA]`

A settled run's whole output — the full JSON even when GET /scripts/runs/{run_id} carries a preview (output_truncated); null for a run that wrote none or has not settled. Only for the person who started the run, or, for a run an automation's step started, someone who may read that step's output on the automation's run: anyone else is 403 with detail.code = SCRIPT_RUN_DETAILS_FORBIDDEN.

`GET /api/v0/scripts/runs/{run_id}/output`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--run-id` | `string` | Yes | Unique identifier of the run |

#### `athena scripts list-runs` `[BETA]`

List the script's runs, newest first, with offset pagination; use next_offset for the next page. Each run's output and error message are filled only where details_visible.

`GET /api/v0/scripts/{asset_id}/runs`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the script asset |
| `--limit` | `integer` | No | Maximum number of runs per page (1-100) |
| `--offset` | `integer` | No | Number of runs to skip for pagination |

#### `athena scripts run` `[BETA]`

Run the script's newest saved version (its live source when it has none) as the caller, in a fresh sandbox with no secrets. Needs VIEW on the script. Answers at once with the queued run; poll GET /scripts/runs/{run_id} for its status and output. The args of a script run as a program are validated against its args_schema first (a script whose entrypoint names a function answers a wrong argument with its own error, on the run): a refusal is 400 with detail.code = SCRIPT_RUN_REFUSED, detail.reason = the executor's code and detail.issues[] naming each problem's path and message. A script that acts in Athena as whoever runs it is given athena_api_key, athena_run_token and athena_base_url by Athena, and one that does so in Databricks is given databricks_access_token, each when the script takes it as plain text: leave them out, and send no key or token of your own as an argument. Send an Idempotency-Key header to make the request safe to retry: the same key from the same caller for the same script with the same args answers the run it started. The same key with other args is refused (400, detail.reason = idempotency_key_conflict) and starts nothing: use a new key for a new input. The args are compared after validation has filled their defaults, so the order of keys, a default left out and 1 against 1.0 make no difference. A run that was claimed but could not be handed to the worker is settled sandbox_unavailable and answered 503.

`POST /api/v0/scripts/{asset_id}/run`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the script asset |
| `--idempotency-key` | `string` | No | Caller-chosen key that makes the request safe to retry. The same key from the same caller for the same script with the same args answers the run it started instead of starting another. The same key with other args is refused 400 with detail.reason = idempotency_key_conflict. |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

---

### `athena semantic-model`

#### `athena semantic-model export` `[BETA]`

Run a metric query and answer its rows as a CSV or XLSX file, up to 150000 rows. The same access checks as the query endpoint apply. Rows are in the order asked for, ties by the grouping columns.

`POST /api/v0/semantic-model/{asset_id}/export`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena semantic-model generate-token` `[BETA]`

Generate a short-lived JWT token for direct access to the semantic model's Cube REST API. Use this token to query /cubejs-api/v1/load and /cubejs-api/v1/meta directly. Token expires after 1 hour. The token carries only a credential-free, user/workspace/schema-scoped authorization grant — database credentials are NOT included and are resolved server-side by Cube via callback. Lakehouse-backed models must use the authenticated query endpoint instead so namespace permissions are checked per query.

`POST /api/v0/semantic-model/{asset_id}/generate-token`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena semantic-model get-meta` `[BETA]`

Get metadata for a semantic model including all cubes, measures, dimensions, segments, and joins.

`GET /api/v0/semantic-model/{asset_id}/meta`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena semantic-model query` `[BETA]`

Execute a metric query against a semantic model. Specify measures, optional dimensions, filters, and time dimensions. Returns structured data rows.

`POST /api/v0/semantic-model/{asset_id}/query`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena sessions`

#### `athena sessions download` `[BETA]`

Download a session's message history. Formats: 'trace' (default — every message fully serialized, including tool calls, tool results, reasoning, and token usage), 'messages' (just the user/agent conversation turns as plain text), 'markdown' (the conversation rendered as a readable transcript), or 'stats' (aggregate metrics: message/tool-call counts, token usage, duration). All formats return JSON except 'markdown', which returns text/markdown.

`GET /api/v0/sessions/{asset_id}/download`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the session asset to download |
| `--export-format` | `trace | messages | markdown | stats` | No | Which representation to download: 'trace' (full trace with all tool calls), 'messages' (user/agent turns only), 'markdown' (readable transcript), or 'stats' (aggregate metrics) |

#### `athena sessions get` `[BETA]`

Retrieve a single session by its asset ID, including state, originating channel, agent/model, message count, and cost.

`GET /api/v0/sessions/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the session asset to retrieve |

#### `athena sessions list` `[BETA]`

Retrieve a paginated list of agent sessions (conversations) with optional title search, state filtering, source channel filtering, date range filtering, and sorting. By default, AOP/workflow runs, Automation runs and branched sub-sessions are excluded, and only sessions in the caller's current workspace are visible — pass `workspace_id` to list sessions in another workspace the caller belongs to.

`GET /api/v0/sessions`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--query` | `string` | No | Keyword to search session titles (case-insensitive) |
| `--state` | `string` | No | Execution state(s) to filter by (e.g. 'running', 'completed'). Matched against the session's canonical run status (status_v2); 'running' only matches sessions updated within the last 12 hours. Repeat the parameter or pass a comma-separated list. |
| `--source-channel` | `string` | No | Originating channel(s) to filter by (e.g. 'web', 'api', 'agent_email'). Repeat the parameter or pass a comma-separated list. |
| `--session-type` | `string` | No | Session kind(s) to include: 'session', 'video_session', 'desktop_session'. Repeat the parameter or pass a comma-separated list. |
| `--app-id` | `string` | No | Only include sessions belonging to this application identifier |
| `--include-sub-sessions` | `boolean` | No | Include branched sub-sessions (excluded by default) |
| `--include-task-sessions` | `boolean` | No | Include AOP/workflow task runs and Automation runs (excluded by default) |
| `--favorites-only` | `boolean` | No | Only include sessions the calling user pinned |
| `--needs-you-only` | `boolean` | No | Only include sessions the calling user started that need them and changed in the last 30 days: paused on an approval or a question, or ended in the last seven days with a next step they have not dismissed. The response then carries needs_you_only: true; a server that predates the filter sends no such field and lists every session. At most the 500 sessions that may need the caller and changed last are read, whatever sort is asked for. A session that needs the caller only for its pull request is not found. |
| `--aop-asset-id` | `string` | No | Only include task sessions originating from this AOP asset identifier |
| `--workspace-id` | `string` | No | Workspace to list sessions from. Defaults to the caller's current workspace; any other workspace the caller is a member of can be requested explicitly. |
| `--trigger-type` | `string` | No | Trigger type(s) to filter by (e.g. 'schedule', 'api', 'email'). Repeat the parameter or pass a comma-separated list. |
| `--created-after` | `string` | No | Only include sessions created at or after this ISO 8601 timestamp |
| `--created-before` | `string` | No | Only include sessions created at or before this ISO 8601 timestamp |
| `--sort-by` | `updated_at | created_at | title` | No | Field to sort by |
| `--sort-direction` | `asc | desc` | No | Sort direction |
| `--limit` | `integer` | No | Maximum number of sessions to return per page (1-500) |
| `--offset` | `integer` | No | Number of sessions to skip for pagination |

#### `athena sessions mark-read` `[BETA]`

Record that the calling user has read the session as of now, clearing its unread indicator. Idempotent: repeated calls only move the read receipt forward.

`POST /api/v0/sessions/{asset_id}/read`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the session asset to mark as read |

#### `athena sessions mark-unread` `[BETA]`

Clear the calling user's read receipt so the session shows as unread again. Idempotent: repeated calls leave the session unread.

`POST /api/v0/sessions/{asset_id}/unread`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | Unique identifier of the session asset to mark as unread |

---

### `athena subscriptions`

#### `athena subscriptions manage` `[BETA]`

See and change your watches and waits: list them, show one, read what one heard without ending your turn (events: ids and counts only; re-read the asset for its content), and cancel, pause, resume, renew or snooze one.

`POST /api/v0/tools/subscriptions/manage`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena subscriptions wait` `[BETA]`

Continue this conversation at a time, then end your turn: once at an instant (at) or after a delay (after, e.g. 15m or 7d), or on a cron, at most 90 days ahead. The wake arrives as a new turn with your note. When you are waiting on a pull request's checks or reviews, name it in early_on and the wait ends as soon as there is news, instead of at its time. stop cancels this conversation's pending one-off wakes.

`POST /api/v0/tools/subscriptions/wait`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena subscriptions watch` `[BETA]`

Continue this conversation when something happens, then end your turn. Watch an asset you can open, an item in a connection's catalog (a Slack thread, a GitHub pull request, an email thread in your mailbox) or a link to one, for events its capability card offers; each matching event continues this conversation as a new turn, with your note. Mail can be narrowed to senders or participants by address or domain (filters.senders, filters.participants). Filters, conditions and a deadline narrow it; a pull request or issue watch may end with it (limits.until). Bounded by a run budget and an expiry (24h by default, 7 days at most, 90 days with until). Never polls.

`POST /api/v0/tools/subscriptions/watch`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena system`

#### `athena system acknowledge-incident` `[BETA]`

Acknowledge an open incident: the caller owns it now. Needs edit permission on the incident's project; recorded on the timeline with the caller's ref and announced as incident.updated. Refused with 409 (detail.code INCIDENT_NOT_ACTIVE, detail.reason already_acknowledged, invalid_transition or incident_closed) when the incident is not open.

`POST /api/v0/incidents/{incident_id}/acknowledge`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--incident-id` | `string` | Yes | Unique identifier of the incident |

#### `athena system check` `[BETA]`

Queue a manual run of the environment's generated detector — the same check its schedule runs, as its own principal: every node read (events first, budgeted probes second, never a wake), health rows recorded, one system.health.changed per transition. Returns the run id; poll GET /automations/runs/{run_id}, then re-read the map. Refused with 409 (detail.code SYSTEM_SPEC_NOT_DEPLOYED) when the environment has no generated detector — publish the spec, or promote it to production, first.

`POST /api/v0/projects/{project_id}/system/check`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--project-id` | `string` | Yes | Unique identifier of the project asset |
| `--environment` | `development | production` | No | The spec environment: development (the default) or production. Health and incidents are kept per environment and never mix. |

#### `athena system get` `[BETA]`

A project's system map in one environment: every node of the effective spec version with its health reading (state, reason, since, freshness, deadline, last writer), the edges, the active incidents and the generated detector and healer — the same map the GraphQL projectSystem query returns. A node whose bound asset is not shared with the caller is hidden (key and type only, state hidden) and counted in hidden_count; counts, edges and incidents cover only what the caller can see. published is false before the first publish. Reads only; nothing is probed.

`GET /api/v0/projects/{project_id}/system`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--project-id` | `string` | Yes | Unique identifier of the project asset |
| `--environment` | `development | production` | No | The spec environment: development (the default) or production. Health and incidents are kept per environment and never mix. |

#### `athena system get-incident` `[BETA]`

One incident with its timeline. The incident is resolved inside the caller's workspace and to its project first: an unknown id, another workspace's incident, a project the caller cannot view, and an incident whose opened-on asset or node binding is not shared with the caller all read 404.

`GET /api/v0/incidents/{incident_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--incident-id` | `string` | Yes | Unique identifier of the incident |

#### `athena system list-incidents` `[BETA]`

A project's incidents, newest first, optionally narrowed to one environment and to states — the same page the GraphQL projectSystemIncidents query returns. An incident is listed only when the caller can view the asset it was opened on and its node's current binding; the others are counted in hidden_count and never returned. Offset-paginated: pass next_offset as offset for the next page.

`GET /api/v0/incidents`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--project-id` | `string` | Yes | The project whose incidents to list |
| `--environment` | `string` | No | Only this spec environment; both when omitted |
| `--state` | `string` | No | Only these states (repeat the parameter or separate with commas): open, acknowledged, mitigating, resolved, closed |
| `--limit` | `integer` | No | Page size (1 to 200) |
| `--offset` | `integer` | No | Incidents to skip; the previous page's next_offset |

#### `athena system resolve-incident` `[BETA]`

Resolve an active incident with a reason, recorded on its timeline and announced as incident.resolved; the detector's sweep closes it after the spec's close_after_resolved window. Needs edit permission on the incident's project. Refused with 409 (detail.code INCIDENT_NOT_ACTIVE) when the incident is already resolved or closed, and with 400 (detail.code INCIDENT_REFUSED, detail.reason reason_required) for a blank reason.

`POST /api/v0/incidents/{incident_id}/resolve`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--incident-id` | `string` | Yes | Unique identifier of the incident |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena tasks`

#### `athena tasks claim` `[BETA]`

Take a task as the caller's to work on now, for a lease (30 minutes unless lease_minutes says otherwise, from 1 minute to 24 hours), or renew a claim the caller already holds. Needs edit access. Refused while the task is done, held for a person, assigned to someone else, waiting on an open task, or claimed by someone else. With a worker's name the claim is that worker's: another worker of the same caller is refused it while it is live. A claim lapses when its lease runs out: renew it by claiming again while you work. Claiming grants nothing.

`POST /api/v0/tasks/{asset_id}/claim`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The task's asset id. |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena tasks claim-next` `[BETA]`

Take the next ready task of a queue as the caller's to work on now: the first open task of the workspace the caller can change that nobody is working on, that is not held for a person and that waits on no open task. The caller's own tasks come first, then tasks assigned to nobody, each soonest due first by day; a task assigned to someone else is never taken. Narrow the queue with labels (a task must carry all of them) and a folder or project. It answers the task it claimed, or nothing_ready with how the queue stands in numbers: no task that was passed over is named. A blank label or folder id is refused, never ignored. Open to a person's own key or token; a credential acting as an agent or an automation is refused.

`POST /api/v0/tasks/claim-next`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tasks create` `[BETA]`

Create a task (an assignable to-do) in a workspace the caller belongs to, with an optional due date and time, priority, assignee, labels, links to the records it is about and a folder or project to put it in. It is the caller's own unless assignee_ref names someone who can already open it (assigning never shares it), or is null or the word nobody, which leaves it for whoever claims it. Each link must be a record the caller can open, and a parent folder needs edit access.

`POST /api/v0/tasks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tasks create-plan` `[BETA]`

Create up to 15 tasks in one call, with which of them wait on which: each item is a new task's fields, an optional key (its own name in the plan) and needs (other items' keys, or tasks that already exist, by T-number or asset id). The plan is checked whole before anything is created: a bad field, a key used twice, a loop, a task in needs the caller cannot open, or anything creating one of the tasks alone would refuse, refuses the plan and names the item. Tasks are then created one at a time, each with what it waits on, and a plan cannot be undone as a whole: one that stops part way answers partly_created with the tasks that exist. Send an idempotency key (in the body, or as the Idempotency-Key header) so that a retry within 24 hours creates only what is missing and answers the same tasks.

`POST /api/v0/tasks/plans`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--idempotency-key` | `string` | No | Optional caller-chosen key that makes the plan safe to retry (1 to 64 letters, digits, - or _); the same as idempotency_key in the body. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tasks get` `[BETA]`

One task the caller can open: its status, due date, priority, assignee, labels, the records it links (each read with the caller's own access: one they can't open shows its kind only), whether they may change it, and how it stands: who is working on it and until when, why it waits on a person, the tasks it waits on (those the caller can open, and how many they can't), what the work produced and the outside items it is linked to.

`GET /api/v0/tasks/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The task's asset id. |
| `--worker` | `string` | No | Your own name for the worker that is calling (1 to 64 letters, digits, -, _ or .), for when several workers share one API key. A claim made with a name is that worker's: another worker of the same caller is refused the task while the claim is live, and only the same name renews it or gives it back. Left out, the call is the caller's own, as from the app. The name is yours to choose and grants nothing. |

#### `athena tasks hold` `[BETA]`

Hold an open task for a person: say in one line what it waits for (a question, an approval, or that the work failed). A held task stays open but is not ready, and nobody can claim it until the hold is lifted; the tasks that wait on it keep waiting. Holding ends any claim on the task and tells its assignee and followers. Holding a task already held replaces its hold. Needs edit access. A credential acting as an agent or an automation holds only a task it holds the claim on, or that nobody does.

`PUT /api/v0/tasks/{asset_id}/hold`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The task's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tasks list` `[BETA]`

The tasks of a workspace the caller belongs to that they can open, soonest due first (tasks with no due date last, newest first). Open tasks unless status says otherwise. Filter by assignee (me for the caller's own), due dates (calendar days, inclusive), a label's name or a record the task links. A listed task carries no links and a null can_edit: read one task for them. Each says how it stands: who is working on it, whether it is held for a person, what it waits on and whether it is ready.

`GET /api/v0/tasks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes | The workspace to list; the caller must be a member. |
| `--assignee-ref` | `string` | No | Only tasks assigned to this user_… or agent_asset_…, or me. |
| `--status` | `open | done | all` | No | open (the default), done or all. |
| `--due-on-or-before` | `string` | No | YYYY-MM-DD: only tasks due on or before this day. |
| `--due-on-or-after` | `string` | No | YYYY-MM-DD: only tasks due on or after this day. |
| `--label` | `string` | No | Only tasks with a label of this name, whatever its case. |
| `--linked-id` | `string` | No | Only tasks that link this asset or ontology object id. |
| `--limit` | `integer` | No | At most this many tasks. |
| `--worker` | `string` | No | Your own name for the worker that is calling (1 to 64 letters, digits, -, _ or .), for when several workers share one API key. A claim made with a name is that worker's: another worker of the same caller is refused the task while the claim is live, and only the same name renews it or gives it back. Left out, the call is the caller's own, as from the app. The name is yours to choose and grants nothing. |

#### `athena tasks release-claim` `[BETA]`

Give back a task the caller holds, so someone else can claim it. Only the caller's own claim is dropped: with a worker's name, the claim that worker made (or one made with no worker named). A task the caller does not hold is answered as it stands, with nothing changed.

`DELETE /api/v0/tasks/{asset_id}/claim`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The task's asset id. |
| `--worker` | `string` | No | Your own name for the worker that is calling (1 to 64 letters, digits, -, _ or .), for when several workers share one API key. A claim made with a name is that worker's: another worker of the same caller is refused the task while the claim is live, and only the same name renews it or gives it back. Left out, the call is the caller's own, as from the app. The name is yours to choose and grants nothing. |

#### `athena tasks release-hold` `[BETA]`

Lift the hold on a task, so it is ready again (or waits on the tasks it still waits on). Needs edit access. A task that is not held is answered as it stands, with nothing changed.

`DELETE /api/v0/tasks/{asset_id}/hold`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The task's asset id. |

#### `athena tasks set-blocked-by` `[BETA]`

Say which tasks must be done before this one: the whole list, by asset id or by number (T-12). The task is not ready, and cannot be claimed, while one of them is still open. Each must be a task of the same workspace the caller can open, never the task itself and never one that already waits on it; at most 50. A task it already waits on that the caller cannot open stays. Needs edit access.

`PUT /api/v0/tasks/{asset_id}/blocked-by`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The task's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tasks set-status` `[BETA]`

Mark a task done (completed, or not_planned: won't do), or open it again. Needs edit access, and the task must not be in the trash. Marking it done records who, when and why, and with note what the work produced; it ends any claim and any hold on the task. Reopening clears them all, and the answer says who had completed the task, when, and the note the reopening cleared (already_done_by_ref, already_done_at, previous_completion_note). Marking done a task that is done already is not refused: who completed it and when stay, a reason or note sent replaces the one it had, and the answer says so (already_done, with who had completed it, when, and the note it had).

`POST /api/v0/tasks/{asset_id}/status`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The task's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tasks update` `[BETA]`

Change a task: a field left out is kept, and an explicit null clears it (title and status cannot be cleared). Needs edit access, and the task must not be in the trash. labels and links are replaced whole; links already on it that the caller cannot open are kept. add_labels and remove_labels name labels instead and are applied to the labels the task carries now, so two callers that each add one both keep theirs (never with labels in one change). Marking it done records who and when.

`PATCH /api/v0/tasks/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The task's asset id. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena threads`

#### `athena threads batch-stop` `[BETA]`

Stop multiple running thread executions in a single request. This endpoint accepts thread IDs (the same IDs used with the single-thread stop endpoint). Each thread is stopped independently - failures for individual threads do not affect other threads in the batch.

`POST /api/v0/threads/stop`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena threads batch-stop-by-asset-id` `[BETA]`

Stop multiple running thread executions by asset ID in a single request. This is useful for stopping many AOP executions at once from the UI. Each thread is stopped independently - failures for individual threads do not affect other threads in the batch.

`POST /api/v0/threads/batch-stop`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena threads get-status` `[BETA]`

Check the status of a thread execution by thread ID. Returns thread status and associated conversation asset information for tracking progress.

`GET /api/v0/threads/{thread_id}/status`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--thread-id` | `string` | Yes | The unique thread ID to check status for |
| `--include-messages` | `string` | No | Whether to materialize checkpoint messages. By default, deployments with lightweight active reads enabled omit messages while a run is scheduled, queued, or running, and include them once it is terminal. Set true to force messages or false to skip them. |

#### `athena threads get-status-batch` `[BETA]`

Read the lifecycle status of up to 200 threads in one call, whether they were started by `POST /aop/execute-async` or `POST /aop/execute-batch`. Returns aggregate counts plus one compact entry per thread (status, terminal flag, output availability, timestamps) without loading any messages; fetch results with `GET /threads/{thread_id}/status` once `output_available` is true. Only threads you launched are returned: unknown IDs and other users' threads are listed in `not_found` and are indistinguishable.

`POST /api/v0/threads/status-batch`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena threads stop` `[BETA]`

Stop a running thread execution. This will stop the thread if it is currently running and mark it as cancelled.

`POST /api/v0/threads/{thread_id}/stop`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--thread-id` | `string` | Yes | The unique thread ID to stop |

---

### `athena toolkits`

#### `athena toolkits get` `[BETA]`

Get a single toolkit by identifier or alias. A toolkit the caller cannot see answers 404.

`GET /api/v0/toolkits/{toolkit_key}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--toolkit-key` | `string` | Yes |  |

#### `athena toolkits list` `[BETA]`

List the toolkits available in this workspace. A toolkit is a named group of related tools. Open to every workspace member; each caller sees only the toolkits and tools visible to them.

`GET /api/v0/toolkits`

---

### `athena tools`

#### `athena tools data-frame` `[BETA]`

Read a tabular asset as a JSON data frame.

Returns `columns`, an optional `index`, and `data` rows (pandas "split"
orientation) for an asset the caller can read: an Athena spreadsheet, a
file-backed live spreadsheet (SharePoint, OneDrive, Drive, iManage), or an
uploaded CSV, TSV, Excel or Parquet file. `row_limit` caps the rows
returned, `columns` selects columns by name or position, `sheet_name` picks
the sheet of an Excel file (the first by default), and `separator` sets the
delimiter of a CSV file (a TSV file is always read tab-separated). A CSV or
TSV whose rows have different numbers of fields, such as a multi-section
export, is read whole: every row is padded with empty cells to the widest
row, and the first row is the header. Any other asset type is a 415; a file
the parser cannot read is a 500 carrying the parser's message.

`GET /api/v0/tools/file/data-frame`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--row-limit` | `string` | No |  |
| `--index-column` | `string` | No |  |
| `--columns` | `string` | No | should be a list of strings or a list of integers |
| `--sheet-name` | `string` | No | only for excel files |
| `--separator` | `string` | No | only for csv files |

#### `athena tools get-asset-capabilities` `[BETA]`

List the read_asset capabilities for every supported asset type: available output formats, the default format, accepted and preferred anchors, and the pagination protocol. Static metadata; no asset access required.

`GET /api/v0/tools/asset/capabilities`

#### `athena tools get-asset-chunks` `[BETA]`

Get the chunks of a file.

`POST /api/v0/tools/asset/chunks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools get-asset-content` `[BETA]`

Get the content of an asset.

`GET /api/v0/tools/asset/content`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--include-comments` | `boolean` | No |  |

#### `athena tools get-asset-screenshot` `[BETA]`

Get a screenshot of a specific page from an asset.

`GET /api/v0/tools/asset/screenshot`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |
| `--page-number` | `integer` | No |  |

#### `athena tools get-definition` `[BETA]`

Get one tool's definition and argument schema. Open to every workspace member; a tool the caller cannot see answers 404.

`GET /api/v0/tools/{tool_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--tool-id` | `string` | Yes |  |

#### `athena tools invoke` `[BETA]`

Invoke a tool synchronously and return its result. Restricted to environment administrators, except for the tools the listing reports as invocable for the caller. Policy refusals (unknown tool, not permitted, needs approval, wrong surface) are HTTP errors; a tool that runs and fails returns 200 with success=false.

`POST /api/v0/tools/{tool_id}/invoke`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--tool-id` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools list-contents` `[BETA]`

List contents of an asset (Folder, Collection, Project) or entire workspace in a tree structure.

`GET /api/v0/tools/contents`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | No |  |
| `--include-asset-details` | `boolean` | No |  |
| `--include-system-files` | `boolean` | No |  |

#### `athena tools list-definitions` `[BETA]`

List tools with their argument schemas. Filter by toolkit, or to only those the caller can invoke over HTTP. Open to every workspace member; invoking most tools over HTTP is restricted to environment administrators, and invocable and refusal_reason say which ones this caller can invoke.

`GET /api/v0/tools`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--toolkit` | `string` | No | Only return tools in this toolkit (identifier or alias). |
| `--invocable-only` | `boolean` | No | Only return tools the caller can currently invoke over HTTP. |

#### `athena tools raw-data` `[BETA]`

Stream an asset's raw file data. Prefer GET /api/v0/assets/{asset_id}/download for downloads: it converts native collaborative assets to their canonical Office format (documents to .docx, spreadsheets to .xlsx, presentations to .pptx), prefers original over converted bytes, sets a Content-Disposition filename, and fails with an HTTP error instead of degrading to a text summary of the asset.

`GET /api/v0/tools/file/raw-data`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes |  |

#### `athena tools read-asset` `[BETA]`

Read one or more assets with citation-style anchors, output format selection (text/json/image), and pagination. Each result discloses the asset type's read capabilities and returns a structured teaching error when a read fails. Mirrors the agent's read_asset tool.

`POST /api/v0/tools/asset/read`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools save-asset` `[BETA]`

Save a file as an asset in the target workspace. Send the file as the multipart form field `file`. `parent_folder_id` and `workspace_id` are optional and may be sent either as query parameters or as multipart form fields next to `file`; sent both ways, the two values must match (a 400 otherwise). The asset is saved into `workspace_id` (default: the caller's current workspace) and filed into `parent_folder_id` (default: the caller's default folder), which must be a folder in that workspace the caller can edit. A file made from another asset (a video from a film) can name it in `exported_from_asset_id`, sent either way too: the new asset is linked to the one it came from. An agent's run that made the same file again sends `in_place_of` with it, the file it exported before, which then gets a new version instead of a new asset beside it. A graphic's file (.vectorcraft) makes no graphic yet: sent by a caller who may create graphics it is refused (422) and not stored, and sent by anyone else it is saved as the file it is. To save over an existing graphic that has a saved file instead of creating an asset, send `asset_id` (and `based_on_sha256`, the save the file was changed from), as query parameters or form fields.

`POST /api/v0/tools/file/save`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--parent-folder-id` | `string` | No | Identifier of the folder into which the asset should be saved |
| `--workspace-id` | `string` | No | Identifier of the workspace to save the asset into. Defaults to the caller's current workspace. The caller must be a member of the specified workspace. |
| `--asset-id` | `string` | No | Save over an existing graphic instead of creating an asset: the identifier of a graphic the caller can edit. The file must be a graphic's file (.vectorcraft) and becomes the graphic's current save. Only an agent's run acting for a person saves over one; any other caller is refused (403). Only a graphic that already has a saved file takes one; any other is refused (409). Cannot be combined with `parent_folder_id`. Sent with `workspace_id`, the graphic must be in that workspace (a 400 otherwise). Any other asset type is refused (404). |
| `--based-on-sha256` | `string` | No | Only with `asset_id`: the lowercase hex SHA-256 of the graphic's save the file was changed from (the file its download answered). When it is not the graphic's current save, or is left out, nothing is written and the request is refused (409). |
| `--exported-from-asset-id` | `string` | No | Identifier of the asset the file was made from (the film a video was exported from, the audio mix a sound was). The saved file is linked to it, so each shows in the other's lineage. The caller must be able to open it; the link gives nobody access to it. |
| `--in-place-of` | `string` | No | Identifier of a file that was exported from `exported_from_asset_id` before. The file sent becomes its next version instead of a new asset: its address, name, folder and sharing stay, and what it was stays in its version history. Only an agent's run acting for a person may send it; every other caller is refused (403). The person needs edit access to both. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena tools agent-identity`

#### `athena tools agent-identity check-access` `[BETA]`

Check whether a member of this run's workspace (by email) can view or edit a specific asset, and report the basis for the answer (creator, explicit share, workspace share, drive membership). Read-only — it never changes any permission. Over HTTP, POST /api/v0/tools/agent-identity/check-access is for environment admins only, and it answers 404 until the deployment turns on its tools registry API (PUBLIC_TOOLS_REGISTRY_API_ENABLED). With an ordinary API key, use GET /api/v0/assets/{asset_id}/access?user_id=..., which reads a member's access on an asset and the grants behind it.

`POST /api/v0/tools/agent-identity/check-access`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools agent-identity list-workspace-members` `[BETA]`

List the (non-suspended) members of this run's workspace with their names, emails, and optionally their workspace roles. Available only when the acting user belongs to the workspace. Over HTTP, POST /api/v0/tools/agent-identity/list-workspace-members is for environment admins only, and it answers 404 until the deployment turns on its tools registry API (PUBLIC_TOOLS_REGISTRY_API_ENABLED). With an ordinary API key, use GET /api/v0/workspaces/{workspace_id}/members, a search of the workspace's people by name or email.

`POST /api/v0/tools/agent-identity/list-workspace-members`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena tools agent-identity who-am-i` `[BETA]`

Describe the identity of THIS run as a typed JSON document: the principal it acts as (a person, a collab agent, or an automation), the acting user (name, email, user id), the run workspace, and — when running as a collab agent — the agent's own identity: title, owner, workspace, reserved email address, phone number and its calling/texting status, enabled channels (SMS, voice, meetings, meeting voice, comments pane, programmatic), Slack binding, and calendar feed availability; and — when the run was started by an automation — the automation: asset id, name, run id, step id, published version and fingerprint, publisher, active grant count and its Treasury principal row. Answers in any run: a plain chat reports principal.kind == 'user'. Anything it could not resolve is listed under notes; it never fails. Over HTTP, POST /api/v0/tools/agent-identity/who-am-i is for environment admins only, and it answers 404 until the deployment turns on its tools registry API (PUBLIC_TOOLS_REGISTRY_API_ENABLED). With an ordinary API key, use GET /api/v0/me.

`POST /api/v0/tools/agent-identity/who-am-i`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

---

### `athena tools asset-graph`

#### `athena tools asset-graph asset-relationships` `[BETA]`

What is related to an asset, and how: where it lives (folder, drive) and what lives in it, the projects and collections that list it, what it was made from and what was made from it (conversions, transcripts, the sources a sheet or deck reads), the sessions, agents, automations and subscriptions that act on it, and who it is shared with. Each line is one of five kinds (lives_in, shared_with, points_to, made_from, acts_on) with when it was made and what made it; busy neighbours are grouped with counts. Use it to answer 'what uses this?', 'where does this come from?' or 'what is this connected to?'. Returns an Open in graph link. Read-only; assets you cannot open are absent.

`POST /api/v0/tools/asset-graph/asset-relationships`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools asset-graph automation-wiring` `[BETA]`

Which automations, schedules and rules are wired to an asset: each automation that watches, reads, writes or runs it (or the asset itself when it is an automation), when each one starts, what its steps do, and where its newest run failed; for an AOP or an agent, the schedules and rules that start it outside Automations. Use it to answer 'what runs on this?' or 'why did this automation fail?'. Returns an Open in graph link. Read-only; nothing runs.

`POST /api/v0/tools/asset-graph/automation-wiring`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools asset-graph explain-asset-access` `[BETA]`

Why a person can or cannot see an asset: the asset gate's verdict (can edit, can view, cannot view, or not a member of its workspace), asked as that person, and each path that admits them (they made it, it was shared with them by name, with the workspace or with a group they are in, they are staff, it is a run of an AOP they can edit), with notes on any fence or untraced rule. Use it when someone asks why a colleague can or cannot open something. Returns an Open in graph link. Read-only; the person is not notified.

`POST /api/v0/tools/asset-graph/explain-asset-access`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena tools calendar`

#### `athena tools calendar list-events` `[BETA]`

List events on the calendar of the caller's connected account.

Reads the primary Google Calendar of a Gmail account or the default calendar
of an Outlook account. `start`/`end` select the events overlapping that
window; without them, Outlook returns recurring series as single entries, so
supply a window to expand them. `title`, `location` and `attendees` filter the
events that were read.

`GET /api/v0/tools/calendar/events`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--title` | `string` | No | Text filter. On Outlook this matches the event title only (`contains(subject, …)`); on Google Calendar it is Google's free-text event search (`q`), which also matches the description, location and attendee names. |
| `--start` | `string` | No | Window start. `start` and `end` select events that overlap the window: an event that begins before `start` but is still running at `start` is included. ISO 8601 with an explicit UTC offset or Z (e.g. `2026-10-01T00:00:00-04:00`); the instant is forwarded in RFC 3339 form. Recurring series are expanded into their instances inside the window. Given only one bound, Google leaves the other side open while Outlook derives it 60 days away. |
| `--end` | `string` | No | Window end (see `start`); must be later than `start` when both are given. ISO 8601 with an explicit UTC offset or Z. |
| `--location` | `string` | No | Only events whose location contains this text. Applied after up to `limit` events have been read from the provider, so narrow the window with `start`/`end` when looking for a specific event. |
| `--attendees` | `string` | No | Only events with at least one of these attendee emails (comma-separated). Applied after up to `limit` events have been read from the provider, so narrow the window with `start`/`end` when looking for a specific event. |
| `--limit` | `integer` | No | Maximum number of events (1-200). |
| `--catalog-id` | `string` | No | Connected email account to use, as the catalog asset id returned by the Athena UI or the assets API. Defaults to the caller's default email account. An id that is not one of the caller's own connected accounts in the current workspace is a 404. |

---

### `athena tools email`

#### `athena tools email create-draft` `[BETA]`

Save a draft in the caller's connected Gmail or Outlook account.

Nothing is sent. The draft appears in the account's Drafts folder, where it
is reviewed, edited and sent from the mail client — that review step is why
drafting is available here while sending is not. Set `reply_to_message_id`
to thread the draft as a reply.

`POST /api/v0/tools/email/draft`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools email get-message` `[BETA]`

Read one message from the caller's connected Gmail or Outlook mailbox.

Returns its headers and its body as plain text, so an agent can keep the
whole email (in a CRM timeline, for example) rather than the search
snippet. Read-only; attachments are not returned.

`GET /api/v0/tools/email/messages/{message_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--message-id` | `string` | Yes | Provider message id, as `GET /tools/email/search` returns it in `results[].id`. |
| `--catalog-id` | `string` | No | Connected email account to use, as the catalog asset id returned by the Athena UI or the assets API. Defaults to the caller's default email account. An id that is not one of the caller's own connected accounts in the current workspace is a 404. |

#### `athena tools email search` `[BETA]`

Search the caller's connected Gmail or Outlook mailbox.

Results come from the connected account the caller can access in their
current workspace (the default account unless `catalog_id` names another).
Unsent drafts are included and flagged with `is_draft`.

`GET /api/v0/tools/email/search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--query` | `string` | Yes | Search query. Gmail operators (`from:`, `to:`, `subject:`, `has:attachment`, `newer_than:7d`, `-term`, …) are accepted for both providers; operators with no Outlook equivalent are dropped and reported in `ignored_operators`. Use `in:drafts` to search only unsent drafts. |
| `--catalog-id` | `string` | No | Connected email account to use, as the catalog asset id returned by the Athena UI or the assets API. Defaults to the caller's default email account. An id that is not one of the caller's own connected accounts in the current workspace is a 404. |
| `--limit` | `integer` | No | Maximum number of results (1-50). |

---

### `athena tools media-generation`

#### `athena tools media-generation generate-image` `[BETA]`

Generates an image from a text prompt and saves it as an image asset in the workspace. Also edits images: pass existing image assets as reference_image_asset_ids to change or restyle an image, combine several images into one, or keep a person, product or style the same. Runs OpenAI GPT Image 2.5 (Flare) by default; GPT Image 2.5 Sunburst, GPT Image 2, GPT Image 1 and Google Nano Banana (Gemini image models) are selectable in the tool's settings when it is @-mentioned.

`POST /api/v0/tools/media-generation/generate-image`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena tools olympus-drive`

#### `athena tools olympus-drive add-assets-to-favorites` `[BETA]`

Add selected assets to the user's favorites for quick access. Requires that the user has access to each asset (created by user, shared with workspace, or explicitly shared with user).

`POST /api/v0/tools/olympus-drive/add-assets-to-favorites`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive archive-assets` `[BETA]`

Archive one or more assets (soft delete): they leave the workspace and workspace search (search_assets) for every collaborator, and can be restored with unarchive_assets. Each asset needs edit access; a folder takes what it holds with it. The user approves the list before anything is archived. With partial=true (the default) every asset that passes is archived and the rest are reported; with partial=false nothing is archived unless all of them can be.

`POST /api/v0/tools/olympus-drive/archive-assets`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive athena-resources-search` `[BETA]`

Searches Athena resources documentation at resources.athenaintel.com. Contains information about getting started, agents, integrations, applications, use cases, and AOPs. Use this to answer questions about Athena/Olympus features. Provide links to users for the relevant documentation as well.

`POST /api/v0/tools/olympus-drive/athena-resources-search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive create-new-folder` `[BETA]`

Creates a new folder in the workspace. Accepts a folder name and optional parent folder ID as input.

`POST /api/v0/tools/olympus-drive/create-new-folder`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive delete-uploaded-attachments` `[BETA]`

Archives files or images the current user uploaded themselves, such as a chat screenshot that exposes a credential or other sensitive data. Accepts a list of asset IDs. Only assets the current user uploaded can be removed; the user must confirm before anything is archived. Archived assets leave the conversation and the workspace and can be restored by the user.

`POST /api/v0/tools/olympus-drive/delete-uploaded-attachments`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive duplicate-asset` `[BETA]`

Creates a copy of an existing asset. Accepts an asset ID and optional new title as input. Supports documents, spreadsheets, PDFs, images, collections, and AOPs.

`POST /api/v0/tools/olympus-drive/duplicate-asset`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive explore-assets` `[BETA]`

Runs the Asset Explorer's set as the caller: a page of rows and the set's counts come from the same read gate as the explorer and simpleSearch, so an asset the caller cannot open is never listed, counted or named, and a folder the caller cannot open is counted but never named. Explicit ids (asset_ids, related_to_asset_id) pass the asset permission check first. Counts stop after 5 seconds; the answer then says counts_available=false.

`POST /api/v0/tools/olympus-drive/explore-assets`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive in-depth-analysis` `[BETA]`

Performs comprehensive analysis across multiple assets, extracting insights and patterns to address complex queries. Capable of comparing content within the asset, identifying relationships, and synthesizing information. Accepts a list of asset IDs and a detailed query as input. Do NOT use this tool unless the user explicitly asks for an in-depth analysis, or read_asset does not work for the given asset(s). Prefer read_asset first.

`POST /api/v0/tools/olympus-drive/in-depth-analysis`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive join-meeting` `[BETA]`

Join a meeting by providing its URL (Zoom, Google Meet, or Microsoft Teams). Automatically searches your calendar for a matching event and extracts keywords from the event title, description, and attendees. Sends an Athena bot to join the meeting for recording and transcription.

`POST /api/v0/tools/olympus-drive/join-meeting`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive list-contents` `[BETA]`

Lists contents of an asset (Folder, Collection, Project) or the workspace. Accepts asset_id as input. Optional parameters: include_asset_details (default false), include_system_files (default false), page (default 1).

`POST /api/v0/tools/olympus-drive/list-contents`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive move-assets-to-folder` `[BETA]`

Moves assets to a specified folder. Accepts asset IDs and folder ID as input.

`POST /api/v0/tools/olympus-drive/move-assets-to-folder`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive query-meetings` `[BETA]`

Search and filter meeting assets by participant emails, date range, and keywords in summaries. Returns meetings where all specified participant emails are present.

`POST /api/v0/tools/olympus-drive/query-meetings`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive rename-assets` `[BETA]`

Renames existing assets. Accepts asset IDs and new names as input.

`POST /api/v0/tools/olympus-drive/rename-assets`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive search-assets` `[BETA]`

Search for assets in the workspace by name or content. Accepts a search query as input, and lists past sessions by the collab agent that ran them, the surface they started on and their last activity.

`POST /api/v0/tools/olympus-drive/search-assets`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena tools olympus-drive unarchive-assets` `[BETA]`

Restore one or more archived assets to the workspace. Each asset needs edit access; a folder comes back with what its archive took down. The user approves the list before anything is restored. With partial=true (the default) every asset that passes is restored and the rest are reported; with partial=false nothing is restored unless all of them can be.

`POST /api/v0/tools/olympus-drive/unarchive-assets`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena tools sheets`

#### `athena tools sheets clear-formatting` `[BETA]`

Clear formatting from cells in an Athena spreadsheet.

`POST /api/v0/tools/sheets/formatting/clear`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets clear-range` `[BETA]`

Clear a range of cells in an Athena spreadsheet.

`POST /api/v0/tools/sheets/range/clear`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets create-tab` `[BETA]`

Create a new tab in an Athena spreadsheet.

`POST /api/v0/tools/sheets/tab/create`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets create-table` `[BETA]`

Create a table in an Athena spreadsheet.

`POST /api/v0/tools/sheets/table/create`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets delete-cells` `[BETA]`

Delete cells from an Athena spreadsheet.

`POST /api/v0/tools/sheets/cells/delete`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets delete-column` `[BETA]`

Delete columns from an Athena spreadsheet.

`POST /api/v0/tools/sheets/column/delete`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets delete-table-column` `[BETA]`

Delete a column from a table within an Athena spreadsheet.

`POST /api/v0/tools/sheets/table/column/delete`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets duplicate-sheet` `[BETA]`

Duplicate an existing sheet in an Athena spreadsheet.

`POST /api/v0/tools/sheets/sheet/duplicate`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets format-range` `[BETA]`

Apply formatting to a range of cells in an Athena spreadsheet.

`POST /api/v0/tools/sheets/range/format`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets get-table` `[BETA]`

Retrieve table data from an Athena spreadsheet.

`POST /api/v0/tools/sheets/table/get`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets insert-column` `[BETA]`

Insert a column in an Athena spreadsheet.

`POST /api/v0/tools/sheets/column/insert`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets insert-row` `[BETA]`

Insert a row in an Athena spreadsheet.

`POST /api/v0/tools/sheets/row/insert`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets insert-table-column` `[BETA]`

Insert a column in a table within an Athena spreadsheet.

`POST /api/v0/tools/sheets/table/column/insert`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets insert-table-row` `[BETA]`

Insert rows into a table in an Athena spreadsheet.

`POST /api/v0/tools/sheets/table/insert-row`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets update-cell` `[BETA]`

Update a single cell in an Athena spreadsheet.

`POST /api/v0/tools/sheets/cell/update`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets update-range` `[BETA]`

Update a range of cells in an Athena spreadsheet.

With `citations`, each cited cell's source citation is stored with its
value, as the spreadsheet agent's update_sheet_range stores it.

`POST /api/v0/tools/sheets/range/update`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools sheets update-table` `[BETA]`

Update an existing table in an Athena spreadsheet.

`POST /api/v0/tools/sheets/table/update`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena tools structured-data-extractor`

#### `athena tools structured-data-extractor invoke` `[BETA]`

Extract structured data.

tl;dr:
- pass a valid JSON schema in `json_schema`
- pass the page chunks as a list of `Chunk` objects, by default: `{"type": "text", "content": "..."}`
- leave all other fields as default

Detailed configuration (only relevant for complex use cases):

The structured data extractor's architecture follows the map-reduce pattern,
where the asset is divided into chunks, the schema is extracted from each chunk,
and the chunks are then reduced to a single structured data object.

In some applications, you may not want to:

- map (if your input asset is small enough)
- reduce (if your output object is large enough that it will overflow the output length;
    if you're extracting a long list of entities; if youre )
    to extract all instances of the schema).

You can configure these behaviors with the `map` and `reduce` fields.

`POST /api/v0/tools/structured-data-extractor/invoke`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena tools system-operations`

#### `athena tools system-operations dashboard-render` `[BETA]`

Render a dashboard's figure tiles through the figure-render service as the caller and report counts (rendered, rejected, transient, hidden, skipped). Emits dashboard.rendered. Reads only: nothing is persisted; PNG refs arrive with the step output store.

`POST /api/v0/tools/system-operations/dashboard-render`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools system-operations incident-close-resolved` `[BETA]`

The detector's sweep: close the project environment's incidents that were resolved longer ago than the spec's close_after_resolved window (or the given duration). Never touches an active incident. The caller needs EDIT on the project asset.

`POST /api/v0/tools/system-operations/incident-close-resolved`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools system-operations incident-open` `[BETA]`

Open an incident for a system-spec node that will not converge, or touch the one it already has (one open incident per node: a re-trigger appends the failing check, re-evaluates severity and pages nobody). Notifies the spec's on-call people on its channels when the incident opens or escalates to critical; on-call agents are recorded for the agent layer. The caller needs EDIT on the project asset.

`POST /api/v0/tools/system-operations/incident-open`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools system-operations incident-resolve` `[BETA]`

Resolve one of the project's open, acknowledged or mitigating incidents with a reason (the node recovered, or a person fixed it). A resolved or closed incident is refused. The caller needs EDIT on the project asset.

`POST /api/v0/tools/system-operations/incident-resolve`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools system-operations lakehouse-sync-run` `[BETA]`

Admit one run of a lakehouse sync now, outside its schedule. The caller needs EDIT on the sync asset; the run executes as the definition's own principal with the source connection resolved server-side, exactly as a scheduled tick does. Coalesces into an active run. Returns the run id.

`POST /api/v0/tools/system-operations/lakehouse-sync-run`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools system-operations semantic-model-refresh` `[BETA]`

Re-deploy a semantic model's working copy to Cube through the model's own deploy path (validated, staged on an isolated tenant, the deployed alias moved only on success; the deployer must hold every source namespace). The caller needs EDIT on the model asset. Returns the new schema version and hash, or the deploy error.

`POST /api/v0/tools/system-operations/semantic-model-refresh`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools system-operations system-health-check` `[BETA]`

Evaluate every node of a project's published system spec in one environment — events first, budgeted read-only probes second — record one check per node, update each node's health state and emit system.health.changed exactly once per (state, reason) transition. The caller needs VIEW on the project and reads a node only when it can view the node's bound asset. Never wakes, resumes or repairs anything; returns counts and the transitions.

`POST /api/v0/tools/system-operations/system-health-check`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools system-operations system-health-read` `[BETA]`

Read the current health state of a project's nodes in one environment from the health ledger — the digest gate's first step. The caller needs VIEW on the project; only nodes whose bound asset the caller can view are returned. Reads only.

`POST /api/v0/tools/system-operations/system-health-read`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools system-operations system-health-repair-attempt` `[BETA]`

Count one repair attempt on a system-spec node and report the total, whether the spec's after_runbooks_fail budget is spent, and — for an automation node — the inputs of its latest successful run (searched across its newest 500 completed runs) to replay. The caller needs EDIT on the project asset.

`POST /api/v0/tools/system-operations/system-health-repair-attempt`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena tools system-operations system-health-repair-reset` `[BETA]`

Set a system-spec node's repair-attempt counter back to zero once it reads healthy again. The caller needs EDIT on the project asset.

`POST /api/v0/tools/system-operations/system-health-repair-reset`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena tools tasks`

#### `athena tools tasks run-task` `[BETA]`

Run a [task](https://resources.athenaintel.com/docs/task-studio/home) and wait for the result.

Executes a serverless function script or flow synchronously. Server handles polling internally.

When Tool Studio is disabled in the environment, returns HTTP 403 with
detail.code `ENVIRONMENT_FEATURE_DISABLED` and detail.key `task_studio_toolkit`
before creating or running a job. This restriction also applies to administrators.

A task the workspace Tool Registry holds for approval returns HTTP 403 with
detail.code `tool_requires_approval` before running: an API call carries no
approval. Run it from a chat session or behind an automation's approval gate.

`POST /api/v0/tools/tasks/run`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena users`

#### `athena users add-ssh-key` `[BETA]`

Register an SSH public key (the contents of an OpenSSH `.pub` file) on the caller's account. Returns 400 for a malformed or unsupported key, 409 when the key is already registered or the caller has reached the per-account limit.

`POST /api/v0/me/ssh-keys`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena users delete-ssh-key` `[BETA]`

Delete an SSH public key from the caller's account. SSH sessions authenticated with the key are closed by the gateway within a minute. Returns 404 for a key the caller does not own.

`DELETE /api/v0/me/ssh-keys/{key_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--key-id` | `string` | Yes |  |

#### `athena users list-ssh-keys` `[BETA]`

List the SSH public keys registered on the caller's Athena account. A registered key authenticates `ssh <computer_asset_id>@<gateway>` to every computer the caller can edit; keys are not tied to a workspace.

`GET /api/v0/me/ssh-keys`

#### `athena users me` `[BETA]`

Returns basic information about the authenticated user including name, email, workspace details, and all workspaces the user has access to.

`GET /api/v0/me`

#### `athena users me-app-preferences` `[BETA]`

The small settings the caller has kept in one app built on Athena (an application, an app on a computer, a user interface): every key they set there, with its value and when they set it. An app they have set nothing in answers an empty object. The settings are those of the user the credential signs in, never one the request names: no request can name another person. The app is whichever the path names among the apps that person may open; the credential does not say which app is calling. Not a place for secrets: never store a password, a token or a key here. A value is not sealed at rest and is returned as stored to any client signed in as the person.

`GET /api/v0/me/app-preferences/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The app's asset id: an application, a computer or a user interface. |

#### `athena users me-email-preferences` `[BETA]`

The caller's email preferences for agent-sent mail in their current workspace: the domains and specific addresses they have approved as recipients, plus their custom drafting instruction. Built for computer-asset apps that compose or send email on the user's behalf, so they apply the same recipient policy the chat email tools enforce — a recipient is approved when its full address is in `approved_emails` or its domain is in `approved_domains` (both compared case-insensitively). Read-only: the policy is edited from Settings → Email & Meetings (`manage_url`).

`GET /api/v0/me/email-preferences`

#### `athena users me-sources` `[BETA]`

Counts of the caller's connected Microsoft 365 sources (mail, files, sites, chats) plus live SharePoint provisioning progress. Built for computer-asset apps to render a 'setting up your sources' state right after a viewer's first sign-in, while the background fan-outs are still filling in SharePoint and Teams.

`GET /api/v0/me/sources`

#### `athena users set-me-app-preferences` `[BETA]`

Set and remove the caller's small settings in one app built on Athena, and answer what they hold there after the write. The request is applied whole or not at all. The last writer wins per key by changed_at (never later than the server's clock): a key whose stored change is the same or newer is left as it is, which is not an error. A removed key is gone, so setting it again later stores it whatever its changed_at. Limits: A key is 1 to 64 characters: a lowercase letter or digit first, then lowercase letters, digits, dots, underscores or hyphens. A value is JSON of at most 4096 bytes serialized; at most 32 keys in one request and 64 per person in one app after it. The settings are those of the user the credential signs in, never one the request names: no request can name another person. The app is whichever the path names among the apps that person may open; the credential does not say which app is calling. Not a place for secrets: never store a password, a token or a key here. A value is not sealed at rest and is returned as stored to any client signed in as the person.

`PUT /api/v0/me/app-preferences/{asset_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--asset-id` | `string` | Yes | The app's asset id: an application, a computer or a user interface. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

### `athena workspaces`

#### `athena workspaces create-presence-token` `[DEPRECATED]`

Retired: this operation mints nothing and always answers 410 Gone. Read the roster with POST /api/v0/workspaces/{workspace_id}/presence/roster instead, which Athena answers itself, with no realtime connection to keep. It used to mint a read-only token for a workspace's live presence feed; Athena no longer serves that feed to anything but itself.

`POST /api/v0/workspaces/{workspace_id}/presence-token`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes | The workspace whose presence feed to read. |

#### `athena workspaces get-configuration` `[BETA]`

Retrieve the configuration for a workspace. Includes disclaimer settings. Requires workspace owner or admin permissions.

`GET /api/v0/workspaces/{workspace_id}/configuration`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes |  |

#### `athena workspaces get-presence-roster` `[BETA]`

Admin only: call with the viewing user's own session token, which an app served from a computer receives for its viewer when that viewer created the computer, or with an admin's own API key or personal token, which reads the roster that admin reads signed in. The key of someone who is not an admin, a device key, a computer-asset sandbox credential and the scoped credential such an app receives for any other viewer are refused. Read one page of who is online in a workspace, active first and then by name, each with the places of theirs the caller may open: a document the caller may not open is absent, or shown only as a project that contains it. Names, emails and avatars come from the member directory; a person who appears offline is absent, and one set Away is listed with no places. The same answer as the People page in Athena. Requires the presence roster to be enabled for the deployment and opted in for the workspace. Poll it; a few seconds apart is enough.

`POST /api/v0/workspaces/{workspace_id}/presence/roster`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes | The workspace whose presence feed to read. |
| `--json` | `JSON` | No | Request body as JSON (or use individual body-field flags) |

#### `athena workspaces get-tool-registry` `[BETA]`

Retrieve the persisted per-workspace Tool Registry policy. The response contains explicit tool overrides; environment feature flags, billing restrictions, and disabled tags may further restrict effective availability. Requires workspace owner or admin permissions.

`GET /api/v0/workspaces/{workspace_id}/tool-registry`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes |  |

#### `athena workspaces get-usage` `[BETA]`

Aggregate LLM token usage (and cost) for one workspace over the last `days` days: workspace totals plus per-member, per-day and per-Computer breakdowns. Token counters are summed from each session's usage ledger; dry-run (test) sessions are reported separately and excluded from the totals. A Computer's LLM gateway usage counts under the Computer's owner. With `gateway_attribution=true`, the calls a Computer's app attributed to a session count in `per_user` under the member who started that session instead (a member with no session of their own in the window has `session_count` 0), `active_users` counts the `per_user` rows returned, and `gateway_attribution` says whether that covers the whole window. Costs and tokens, in total and in the per-day and per-Computer breakdowns, are the same either way; the option reads the calls of up to 100 Computer usage sessions and takes longer. Requires workspace owner or manager (or Athena admin) permissions — the same gate as the in-app Usage page.

`GET /api/v0/workspaces/{workspace_id}/usage`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes |  |
| `--days` | `integer` | No | Reporting window in days, ending now (1-365) |
| `--gateway-attribution` | `boolean` | No | Count a Computer's LLM gateway calls that its app attributed to a session under that session's member in `per_user` |

#### `athena workspaces list-memberships` `[BETA]`

The full membership roster of one workspace with each member's user id, name, email, role and join date — built for usage reporting and licence reconciliation, unlike the share-picker search at `GET /workspaces/{workspace_id}/members`. Removed members are left out unless `include_archived=true`. Pages are ordered by user id; `next_cursor` is returned while more remain. Requires workspace owner or manager (or Athena admin) permissions.

`GET /api/v0/workspaces/{workspace_id}/memberships`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes | Unique identifier of the workspace |
| `--include-archived` | `boolean` | No | Also return memberships that were removed from the workspace |
| `--cursor` | `string` | No | `next_cursor` from the previous page |
| `--limit` | `integer` | No | Maximum memberships per page |

#### `athena workspaces list-usage-sessions` `[BETA]`

Per-session LLM token usage for one workspace — the same rows as the workspace usage CSV export, as JSON. Each session yields one row per provider/model/status combination with its token breakdown and billed cost; dry-run (test) sessions are excluded. A Computer's LLM gateway usage is listed under the Computer's usage session for the day of the call. With `gateway_attribution=true`, the calls a Computer's app attributed to a session are listed under that session instead: those rows carry its id, creation time, member and origin, are marked `gateway_attributed`, and name the Computer usage session in `ledger_session_id`. They stay on the page of that usage session, so with the option on a session's rows can sit on several pages, a provider/model/status combination can repeat for a session, `session_created_at` can be earlier than the window, and the rows of Computer usage sessions no longer add up to the usage report's `computer_cost_usd` (group by `ledger_session_id` to get the default rows back). Every summed column is the same either way. Pick the window with `from`/`to` (UTC dates, inclusive, at most 365 days) or a rolling `days`. Pages are keyset-paginated newest first: `limit` counts sessions, and `next_cursor` is returned while more sessions remain. Requires workspace owner or manager (or Athena admin) permissions.

`GET /api/v0/workspaces/{workspace_id}/usage/sessions`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes | Unique identifier of the workspace |
| `--from` | `string` | No | First UTC day of the window (YYYY-MM-DD); requires `to` |
| `--to` | `string` | No | Last UTC day of the window, inclusive (YYYY-MM-DD); requires `from` |
| `--days` | `integer` | No | Rolling window in days ending now; ignored when `from`/`to` are given |
| `--cursor` | `string` | No | `next_cursor` from the previous page |
| `--limit` | `integer` | No | Maximum sessions per page (each may yield several rows) |
| `--gateway-attribution` | `boolean` | No | List a Computer's LLM gateway calls that its app attributed to a session under that session, and mark every row with `ledger_session_id` and `gateway_attributed` |

#### `athena workspaces resolve-presence` `[BETA]`

Admin only. Resolve the guids a presence feed carries into display titles, asset kinds, and project membership, and optionally list the projects and members of the workspace. Every id is checked against the calling user's own read permission as an ordinary member; anything the caller could not open is omitted rather than reported. Computer-asset sandbox credentials are refused: call with the viewing user's own token. Requires the presence roster to be enabled for the deployment and opted in for the workspace.

`POST /api/v0/workspaces/{workspace_id}/presence/resolve`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes | The workspace whose presence feed to read. |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena workspaces search-members` `[BETA]`

Prefix-search the people an asset in this workspace can be shared with — active members plus external viewers provisioned for the workspace — by email, first name or last name. Built for share pickers: a query of at least two characters is required, results are capped, and only name and email are returned (no user ids). Callers must be a member of the workspace (or a deployment admin). External SSO viewers may search only their own workspace, only see people in their own email domain, receive at most 10 results per call, and hold a per-viewer budget of 120 searches per 10 minutes (429 with Retry-After when exhausted; 503 if the budget cannot be enforced).

`GET /api/v0/workspaces/{workspace_id}/members`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes | Unique identifier of the workspace to search |
| `--q` | `string` | Yes | Search prefix, matched case-insensitively against email, first name and last name |
| `--limit` | `integer` | No | Maximum number of people to return |

#### `athena workspaces update-configuration` `[BETA]`

Update workspace configuration settings. Currently supports updating the workspace disclaimer. Only the fields provided will be updated; other configuration keys are preserved. Requires workspace owner or admin permissions.

`PUT /api/v0/workspaces/{workspace_id}/configuration`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

#### `athena workspaces update-tool-registry` `[BETA]`

Update the default visibility or one per-tool override for a workspace. Requests are partial and idempotent, making this endpoint suitable for configuration automation across many workspaces. Base tools cannot be disabled. Requires workspace owner or admin permissions.

`PATCH /api/v0/workspaces/{workspace_id}/tool-registry`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workspace-id` | `string` | Yes |  |
| `--json` | `JSON` | Yes | Request body as JSON (or use individual body-field flags) |

---

## Global flags

These flags are available on every command:

| Flag | Description |
|------|-------------|
| `--dry-run` | Print the HTTP request without sending it |
| `--json <JSON\|->` | Supply the request body as JSON (or `-` for stdin) |
| `--params <JSON>` | Merge extra parameters as JSON |
| `--format <json\|table\|yaml\|csv>` | Output format (default: `json`) |
| `--output <PATH>` | Write binary responses to a file |
| `--base-url <URL>` | Override the API base URL |
| `--page-all` | Auto-paginate and stream all results |
| `--page-limit <N>` | Max pages to fetch (default: `10`) |
| `-q, --quiet` | Suppress stdout on success |
| `-h, --help` | Print help |
| `-V, --version` | Print version |

