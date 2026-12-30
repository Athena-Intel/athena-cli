pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// How many shares a move into a shared drive ended.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct EndedSharesOut {
    /// Groups it was shared with
    #[serde(default)]
    pub groups: i64,
    /// People who held a share of their own, besides the caller
    #[serde(default)]
    pub people: i64,
    /// Projects whose members could open it
    #[serde(default)]
    pub projects: i64,
    /// Whether it was shared with everyone in the workspace
    #[serde(default)]
    pub whole_workspace: bool,
}

impl EndedSharesOut {
    pub fn builder() -> EndedSharesOutBuilder {
        <EndedSharesOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EndedSharesOutBuilder {
    groups: Option<i64>,
    people: Option<i64>,
    projects: Option<i64>,
    whole_workspace: Option<bool>,
}

impl EndedSharesOutBuilder {
    pub fn groups(mut self, value: i64) -> Self {
        self.groups = Some(value);
        self
    }

    pub fn people(mut self, value: i64) -> Self {
        self.people = Some(value);
        self
    }

    pub fn projects(mut self, value: i64) -> Self {
        self.projects = Some(value);
        self
    }

    pub fn whole_workspace(mut self, value: bool) -> Self {
        self.whole_workspace = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EndedSharesOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`groups`](EndedSharesOutBuilder::groups)
    /// - [`people`](EndedSharesOutBuilder::people)
    /// - [`projects`](EndedSharesOutBuilder::projects)
    /// - [`whole_workspace`](EndedSharesOutBuilder::whole_workspace)
    pub fn build(self) -> Result<EndedSharesOut, BuildError> {
        Ok(EndedSharesOut {
            groups: self.groups.ok_or_else(|| BuildError::missing_field("groups"))?,
            people: self.people.ok_or_else(|| BuildError::missing_field("people"))?,
            projects: self.projects.ok_or_else(|| BuildError::missing_field("projects"))?,
            whole_workspace: self.whole_workspace.ok_or_else(|| BuildError::missing_field("whole_workspace"))?,
        })
    }
}
