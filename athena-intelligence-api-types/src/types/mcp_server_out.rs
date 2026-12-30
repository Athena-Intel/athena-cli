pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// An MCP server Athena offers the workspace.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct McpServerOut {
    /// What it is for.
    #[serde(default)]
    pub description: String,
    /// The name of its Lucide icon, such as `Github`.
    #[serde(default)]
    pub icon: String,
    /// The server's id.
    #[serde(default)]
    pub id: String,
    /// Whether the caller has signed in to it and their agent can use the sign-in. Athena renews a sign-in by itself when it can, so one whose token has run out still counts. The provider may have ended it all the same, which Athena finds out only when it renews it. False for a server that needs none.
    #[serde(default)]
    pub is_connected: bool,
    /// Whether an agent's settings start with it.
    #[serde(default)]
    pub is_enabled_by_default: bool,
    /// The name people read.
    #[serde(default)]
    pub name: String,
    /// Whether each person signs in to it with an account of their own.
    #[serde(default)]
    pub needs_sign_in: bool,
}

impl McpServerOut {
    pub fn builder() -> McpServerOutBuilder {
        <McpServerOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct McpServerOutBuilder {
    description: Option<String>,
    icon: Option<String>,
    id: Option<String>,
    is_connected: Option<bool>,
    is_enabled_by_default: Option<bool>,
    name: Option<String>,
    needs_sign_in: Option<bool>,
}

impl McpServerOutBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn icon(mut self, value: impl Into<String>) -> Self {
        self.icon = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn is_connected(mut self, value: bool) -> Self {
        self.is_connected = Some(value);
        self
    }

    pub fn is_enabled_by_default(mut self, value: bool) -> Self {
        self.is_enabled_by_default = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn needs_sign_in(mut self, value: bool) -> Self {
        self.needs_sign_in = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`McpServerOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`description`](McpServerOutBuilder::description)
    /// - [`icon`](McpServerOutBuilder::icon)
    /// - [`id`](McpServerOutBuilder::id)
    /// - [`is_connected`](McpServerOutBuilder::is_connected)
    /// - [`is_enabled_by_default`](McpServerOutBuilder::is_enabled_by_default)
    /// - [`name`](McpServerOutBuilder::name)
    /// - [`needs_sign_in`](McpServerOutBuilder::needs_sign_in)
    pub fn build(self) -> Result<McpServerOut, BuildError> {
        Ok(McpServerOut {
            description: self.description.ok_or_else(|| BuildError::missing_field("description"))?,
            icon: self.icon.ok_or_else(|| BuildError::missing_field("icon"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            is_connected: self.is_connected.ok_or_else(|| BuildError::missing_field("is_connected"))?,
            is_enabled_by_default: self.is_enabled_by_default.ok_or_else(|| BuildError::missing_field("is_enabled_by_default"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            needs_sign_in: self.needs_sign_in.ok_or_else(|| BuildError::missing_field("needs_sign_in"))?,
        })
    }
}
