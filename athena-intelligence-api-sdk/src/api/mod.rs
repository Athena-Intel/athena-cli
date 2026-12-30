//! API client and types for the Athena Intelligence API
//!
//! This module contains all the API definitions including request/response types
//! and client implementations for interacting with the API.
//!
//! ## Modules
//!
//! - [`resources`] - Service clients and endpoints

pub mod resources;

pub use resources::{
    AgentsClient, AopClient, ApiClient, ApprovalsClient, AssetsClient, AutomationsClient,
    BundlesClient, CapabilitiesClient, CollabAgentsClient, ComputerClient, ConnectorsClient,
    DashboardsClient, DatabasesClient, EventsClient, FavoritesClient, GridsClient, HistoryClient,
    LakehouseNamespacesClient, McpServersClient, MeetingsClient, NotebooksClient,
    PresentationClient, PullRequestsClient, QueryClient, RecentsClient, ScriptsClient,
    SemanticModelClient, SessionsClient, SubscriptionsClient, SystemClient, TasksClient,
    ThreadsClient, ToolkitsClient, ToolsClient, UsersClient, WorkspacesClient,
};

pub use athena_intelligence_api_types::*;
