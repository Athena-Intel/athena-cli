---
name: athena-intelligence-api-custom-commands
description: How to author custom commands for the athena-intelligence-api CLI using the co-generated SDK.
---

# Custom Commands for `athena-intelligence-api`

## Overview

The `athena-intelligence-api` CLI supports user-authored custom commands that are
compiled into the binary alongside the auto-generated API commands.
Custom commands get a fully-wired SDK client that inherits the CLI's
auth, retries, TLS, base URL, and global headers — zero configuration required.

## Architecture

```
cli/athena-intelligence-api/custom.rs    ← Your command handlers (protected by .fernignore)
cli/athena-intelligence-api/sdk.rs       ← Generated bridge: client() + block_on()
cli/athena-intelligence-api/main.rs      ← Generated entrypoint (calls custom::register)
athena-intelligence-api-sdk/             ← Co-generated typed SDK crate
athena-intelligence-api-types/           ← Co-generated typed model crate
```

## Adding a Custom Command

### 1. Edit `cli/athena-intelligence-api/custom.rs`

This file is protected by `.fernignore` — `fern generate` will never
overwrite it. Register commands in the `register()` function:

```rust
use athena_intelligence_api_sdk::api::*;

pub fn register(app: CliApp) -> CliApp {
    let app = app.command(
        clap::Command::new("get-batch-status")
            .about("Get Batch Execution Status")
            .arg(clap::Arg::new("batch_id").required(true))
        ,
        |matches, ctx| {
            let batch_id = matches.get_one::<String>("batch_id").unwrap();
            let client = super::sdk::client(ctx);
            let result = super::sdk::block_on(
                client.aop.get_batch_status(batch_id),
            )?;
            println!("{}", serde_json::to_string_pretty(&result).unwrap());
            Ok(())
        },
    );
    app
}
```

Then build and test:
```bash
cargo build
athena-intelligence-api get-batch-status <batch_id>
```

### 2. Available SDK Clients

The `super::sdk::client(ctx)` call returns a `athena_intelligence_api_sdk::api::Client`
with the following sub-clients:

| Field | Type | Description |
|-------|------|-------------|
| `client.agents` | `athena_intelligence_api_sdk::api::AgentsClient` | agents operations |
| `client.general` | `athena_intelligence_api_sdk::api::GeneralClient` | general operations |
| `client.aop` | `athena_intelligence_api_sdk::api::AopClient` | aop operations |
| `client.approvals` | `athena_intelligence_api_sdk::api::ApprovalsClient` | approvals operations |
| `client.assets` | `athena_intelligence_api_sdk::api::AssetsClient` | assets operations |
| `client.automations` | `athena_intelligence_api_sdk::api::AutomationsClient` | automations operations |
| `client.bundles` | `athena_intelligence_api_sdk::api::BundlesClient` | bundles operations |
| `client.capabilities` | `athena_intelligence_api_sdk::api::CapabilitiesClient` | capabilities operations |
| `client.collab_agents` | `athena_intelligence_api_sdk::api::CollabAgentsClient` | collab_agents operations |
| `client.computer` | `athena_intelligence_api_sdk::api::ComputerClient` | computer operations |
| `client.pull_requests` | `athena_intelligence_api_sdk::api::PullRequestsClient` | pull_requests operations |
| `client.connectors` | `athena_intelligence_api_sdk::api::ConnectorsClient` | connectors operations |
| `client.dashboards` | `athena_intelligence_api_sdk::api::DashboardsClient` | dashboards operations |
| `client.databases` | `athena_intelligence_api_sdk::api::DatabasesClient` | databases operations |
| `client.events` | `athena_intelligence_api_sdk::api::EventsClient` | events operations |
| `client.grids` | `athena_intelligence_api_sdk::api::GridsClient` | grids operations |
| `client.system` | `athena_intelligence_api_sdk::api::SystemClient` | system operations |
| `client.lakehouse_namespaces` | `athena_intelligence_api_sdk::api::LakehouseNamespacesClient` | lakehouse_namespaces operations |
| `client.mcp_servers` | `athena_intelligence_api_sdk::api::McpServersClient` | mcp_servers operations |
| `client.users` | `athena_intelligence_api_sdk::api::UsersClient` | users operations |
| `client.favorites` | `athena_intelligence_api_sdk::api::FavoritesClient` | favorites operations |
| `client.recents` | `athena_intelligence_api_sdk::api::RecentsClient` | recents operations |
| `client.meetings` | `athena_intelligence_api_sdk::api::MeetingsClient` | meetings operations |
| `client.notebooks` | `athena_intelligence_api_sdk::api::NotebooksClient` | notebooks operations |
| `client.query` | `athena_intelligence_api_sdk::api::QueryClient` | query operations |
| `client.scripts` | `athena_intelligence_api_sdk::api::ScriptsClient` | scripts operations |
| `client.semantic_model` | `athena_intelligence_api_sdk::api::SemanticModelClient` | semantic_model operations |
| `client.sessions` | `athena_intelligence_api_sdk::api::SessionsClient` | sessions operations |
| `client.tasks` | `athena_intelligence_api_sdk::api::TasksClient` | tasks operations |
| `client.threads` | `athena_intelligence_api_sdk::api::ThreadsClient` | threads operations |
| `client.toolkits` | `athena_intelligence_api_sdk::api::ToolkitsClient` | toolkits operations |
| `client.tools` | `athena_intelligence_api_sdk::api::ToolsClient` | tools operations |
| `client.agent_identity` | `athena_intelligence_api_sdk::api::AgentIdentityClient` | agent_identity operations |
| `client.asset_graph` | `athena_intelligence_api_sdk::api::AssetGraphClient` | asset_graph operations |
| `client.calendar` | `athena_intelligence_api_sdk::api::CalendarClient` | calendar operations |
| `client.email` | `athena_intelligence_api_sdk::api::EmailClient` | email operations |
| `client.media_generation` | `athena_intelligence_api_sdk::api::MediaGenerationClient` | media_generation operations |
| `client.olympus_drive` | `athena_intelligence_api_sdk::api::OlympusDriveClient` | olympus_drive operations |
| `client.sheets` | `athena_intelligence_api_sdk::api::SheetsClient` | sheets operations |
| `client.structured_data_extractor` | `athena_intelligence_api_sdk::api::StructuredDataExtractorClient` | structured_data_extractor operations |
| `client.system_operations` | `athena_intelligence_api_sdk::api::SystemOperationsClient` | system_operations operations |
| `client.tasks` | `athena_intelligence_api_sdk::api::TasksClient2` | tasks operations |
| `client.history` | `athena_intelligence_api_sdk::api::HistoryClient` | history operations |
| `client.presentation` | `athena_intelligence_api_sdk::api::PresentationClient` | presentation operations |
| `client.subscriptions` | `athena_intelligence_api_sdk::api::SubscriptionsClient` | subscriptions operations |
| `client.workspaces` | `athena_intelligence_api_sdk::api::WorkspacesClient` | workspaces operations |

### 3. Key Patterns

**Get the SDK client** (execution-sharing, fully authenticated):
```rust
let client = super::sdk::client(ctx);
```

**Run an async SDK call from a sync handler:**
```rust
let result = super::sdk::block_on(
    client.some_resource.some_method(args),
)?;
```

**Use typed models for request/response serialization:**
```rust
use athena_intelligence_api_sdk::api::*;
```

### 4. Authentication

Custom commands automatically inherit the CLI's authentication.
The following auth schemes are configured:

- **APIKeyHeader** (header): env `ATHENA_API_KEY`

No manual auth wiring is needed in custom command handlers.

## Regeneration Safety

| File | Regenerated? | Notes |
|------|-------------|-------|
| `cli/athena-intelligence-api/custom.rs` | **No** | Protected by `.fernignore` |
| `cli/athena-intelligence-api/sdk.rs` | Yes | Bridges AppContext → SDK client |
| `cli/athena-intelligence-api/main.rs` | Yes | Calls `custom::register(app)` |
| `athena-intelligence-api-sdk/` | Yes | Co-generated typed SDK crate |
| `athena-intelligence-api-types/` | Yes | Co-generated typed models |

After running `fern generate`, your `custom.rs` is preserved. All
generated code (SDK, types, glue, main.rs) is updated to match the
latest API spec. If the SDK surface changes (renamed methods, new
sub-clients), update your `custom.rs` to match.

## Build & Test

```bash
# Build the CLI (includes custom commands)
cargo build

# Run your custom command
athena-intelligence-api <your-command> [args]

# Run with verbose output for debugging
RUST_LOG=debug athena-intelligence-api <your-command> [args]
```
