pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One page of the agents a caller can open.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AgentListResponseOut {
    /// Whether more agents match.
    #[serde(default)]
    pub has_more: bool,
    /// The agents, in the order asked.
    #[serde(default)]
    pub items: Vec<AgentOut>,
    /// Send it as `cursor` for the next page; null on the last one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}

impl AgentListResponseOut {
    pub fn builder() -> AgentListResponseOutBuilder {
        <AgentListResponseOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AgentListResponseOutBuilder {
    has_more: Option<bool>,
    items: Option<Vec<AgentOut>>,
    next_cursor: Option<String>,
}

impl AgentListResponseOutBuilder {
    pub fn has_more(mut self, value: bool) -> Self {
        self.has_more = Some(value);
        self
    }

    pub fn items(mut self, value: Vec<AgentOut>) -> Self {
        self.items = Some(value);
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`AgentListResponseOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`has_more`](AgentListResponseOutBuilder::has_more)
    /// - [`items`](AgentListResponseOutBuilder::items)
    pub fn build(self) -> Result<AgentListResponseOut, BuildError> {
        Ok(AgentListResponseOut {
            has_more: self.has_more.ok_or_else(|| BuildError::missing_field("has_more"))?,
            items: self.items.ok_or_else(|| BuildError::missing_field("items"))?,
            next_cursor: self.next_cursor,
        })
    }
}
