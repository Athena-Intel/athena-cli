//! Service clients and API endpoints
//!
//! This module contains client implementations for:
//!
//! - **Agents**
//! - **Aop**
//! - **Approvals**
//! - **Assets**
//! - **Automations**
//! - **Bundles**
//! - **Capabilities**
//! - **CollabAgents**
//! - **Computer**
//! - **PullRequests**
//! - **Connectors**
//! - **Dashboards**
//! - **Databases**
//! - **Events**
//! - **Grids**
//! - **System**
//! - **LakehouseNamespaces**
//! - **McpServers**
//! - **Users**
//! - **Favorites**
//! - **Recents**
//! - **Meetings**
//! - **Notebooks**
//! - **Query**
//! - **Scripts**
//! - **SemanticModel**
//! - **Sessions**
//! - **Tasks**
//! - **Threads**
//! - **Toolkits**
//! - **Tools**
//! - **History**
//! - **Presentation**
//! - **Subscriptions**
//! - **Workspaces**

use crate::{ApiError, ClientConfig};

pub mod agents;
pub mod aop;
pub mod approvals;
pub mod assets;
pub mod automations;
pub mod bundles;
pub mod capabilities;
pub mod collab_agents;
pub mod computer;
pub mod connectors;
pub mod dashboards;
pub mod databases;
pub mod events;
pub mod favorites;
pub mod grids;
pub mod history;
pub mod lakehouse_namespaces;
pub mod mcp_servers;
pub mod meetings;
pub mod notebooks;
pub mod presentation;
pub mod pull_requests;
pub mod query;
pub mod recents;
pub mod scripts;
pub mod semantic_model;
pub mod sessions;
pub mod subscriptions;
pub mod system;
pub mod tasks;
pub mod threads;
pub mod toolkits;
pub mod tools;
pub mod users;
pub mod workspaces;
pub struct ApiClient {
    pub config: ClientConfig,
    pub agents: AgentsClient,
    pub aop: AopClient,
    pub approvals: ApprovalsClient,
    pub assets: AssetsClient,
    pub automations: AutomationsClient,
    pub bundles: BundlesClient,
    pub capabilities: CapabilitiesClient,
    pub collab_agents: CollabAgentsClient,
    pub computer: ComputerClient,
    pub pull_requests: PullRequestsClient,
    pub connectors: ConnectorsClient,
    pub dashboards: DashboardsClient,
    pub databases: DatabasesClient,
    pub events: EventsClient,
    pub grids: GridsClient,
    pub system: SystemClient,
    pub lakehouse_namespaces: LakehouseNamespacesClient,
    pub mcp_servers: McpServersClient,
    pub users: UsersClient,
    pub favorites: FavoritesClient,
    pub recents: RecentsClient,
    pub meetings: MeetingsClient,
    pub notebooks: NotebooksClient,
    pub query: QueryClient,
    pub scripts: ScriptsClient,
    pub semantic_model: SemanticModelClient,
    pub sessions: SessionsClient,
    pub tasks: TasksClient,
    pub threads: ThreadsClient,
    pub toolkits: ToolkitsClient,
    pub tools: ToolsClient,
    pub history: HistoryClient,
    pub presentation: PresentationClient,
    pub subscriptions: SubscriptionsClient,
    pub workspaces: WorkspacesClient,
}

impl ApiClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            config: config.clone(),
            agents: AgentsClient::new(config.clone())?,
            aop: AopClient::new(config.clone())?,
            approvals: ApprovalsClient::new(config.clone())?,
            assets: AssetsClient::new(config.clone())?,
            automations: AutomationsClient::new(config.clone())?,
            bundles: BundlesClient::new(config.clone())?,
            capabilities: CapabilitiesClient::new(config.clone())?,
            collab_agents: CollabAgentsClient::new(config.clone())?,
            computer: ComputerClient::new(config.clone())?,
            pull_requests: PullRequestsClient::new(config.clone())?,
            connectors: ConnectorsClient::new(config.clone())?,
            dashboards: DashboardsClient::new(config.clone())?,
            databases: DatabasesClient::new(config.clone())?,
            events: EventsClient::new(config.clone())?,
            grids: GridsClient::new(config.clone())?,
            system: SystemClient::new(config.clone())?,
            lakehouse_namespaces: LakehouseNamespacesClient::new(config.clone())?,
            mcp_servers: McpServersClient::new(config.clone())?,
            users: UsersClient::new(config.clone())?,
            favorites: FavoritesClient::new(config.clone())?,
            recents: RecentsClient::new(config.clone())?,
            meetings: MeetingsClient::new(config.clone())?,
            notebooks: NotebooksClient::new(config.clone())?,
            query: QueryClient::new(config.clone())?,
            scripts: ScriptsClient::new(config.clone())?,
            semantic_model: SemanticModelClient::new(config.clone())?,
            sessions: SessionsClient::new(config.clone())?,
            tasks: TasksClient::new(config.clone())?,
            threads: ThreadsClient::new(config.clone())?,
            toolkits: ToolkitsClient::new(config.clone())?,
            tools: ToolsClient::new(config.clone())?,
            history: HistoryClient::new(config.clone())?,
            presentation: PresentationClient::new(config.clone())?,
            subscriptions: SubscriptionsClient::new(config.clone())?,
            workspaces: WorkspacesClient::new(config.clone())?,
        })
    }
}

pub use agents::AgentsClient;
pub use aop::AopClient;
pub use approvals::ApprovalsClient;
pub use assets::AssetsClient;
pub use automations::AutomationsClient;
pub use bundles::BundlesClient;
pub use capabilities::CapabilitiesClient;
pub use collab_agents::CollabAgentsClient;
pub use computer::ComputerClient;
pub use connectors::ConnectorsClient;
pub use dashboards::DashboardsClient;
pub use databases::DatabasesClient;
pub use events::EventsClient;
pub use favorites::FavoritesClient;
pub use grids::GridsClient;
pub use history::HistoryClient;
pub use lakehouse_namespaces::LakehouseNamespacesClient;
pub use mcp_servers::McpServersClient;
pub use meetings::MeetingsClient;
pub use notebooks::NotebooksClient;
pub use presentation::PresentationClient;
pub use pull_requests::PullRequestsClient;
pub use query::QueryClient;
pub use recents::RecentsClient;
pub use scripts::ScriptsClient;
pub use semantic_model::SemanticModelClient;
pub use sessions::SessionsClient;
pub use subscriptions::SubscriptionsClient;
pub use system::SystemClient;
pub use tasks::TasksClient;
pub use threads::ThreadsClient;
pub use toolkits::ToolkitsClient;
pub use tools::ToolsClient;
pub use users::UsersClient;
pub use workspaces::WorkspacesClient;
