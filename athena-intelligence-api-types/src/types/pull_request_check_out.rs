pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One check on a pull request's newest commit.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PullRequestCheckOut {
    /// The GitHub App that runs it, if one does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    /// When it finished (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<String>,
    /// Once completed: success, failure, neutral, cancelled, skipped, timed_out, action_required, stale or startup_failure. Else null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conclusion: Option<String>,
    /// What the check says of itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether the pull request needs it to be merged.
    #[serde(default)]
    pub is_required: bool,
    /// The check's name.
    #[serde(default)]
    pub name: String,
    /// When it started (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<String>,
    /// queued, in_progress or completed, or another word of GitHub's for a check that has not finished.
    #[serde(default)]
    pub status: String,
    /// Its page, on GitHub or elsewhere.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The GitHub Actions workflow it is part of, if it is of one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow: Option<String>,
}

impl PullRequestCheckOut {
    pub fn builder() -> PullRequestCheckOutBuilder {
        <PullRequestCheckOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PullRequestCheckOutBuilder {
    app: Option<String>,
    completed_at: Option<String>,
    conclusion: Option<String>,
    description: Option<String>,
    is_required: Option<bool>,
    name: Option<String>,
    started_at: Option<String>,
    status: Option<String>,
    url: Option<String>,
    workflow: Option<String>,
}

impl PullRequestCheckOutBuilder {
    pub fn app(mut self, value: impl Into<String>) -> Self {
        self.app = Some(value.into());
        self
    }

    pub fn completed_at(mut self, value: impl Into<String>) -> Self {
        self.completed_at = Some(value.into());
        self
    }

    pub fn conclusion(mut self, value: impl Into<String>) -> Self {
        self.conclusion = Some(value.into());
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn is_required(mut self, value: bool) -> Self {
        self.is_required = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn started_at(mut self, value: impl Into<String>) -> Self {
        self.started_at = Some(value.into());
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn workflow(mut self, value: impl Into<String>) -> Self {
        self.workflow = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PullRequestCheckOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`is_required`](PullRequestCheckOutBuilder::is_required)
    /// - [`name`](PullRequestCheckOutBuilder::name)
    /// - [`status`](PullRequestCheckOutBuilder::status)
    pub fn build(self) -> Result<PullRequestCheckOut, BuildError> {
        Ok(PullRequestCheckOut {
            app: self.app,
            completed_at: self.completed_at,
            conclusion: self.conclusion,
            description: self.description,
            is_required: self.is_required.ok_or_else(|| BuildError::missing_field("is_required"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            started_at: self.started_at,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            url: self.url,
            workflow: self.workflow,
        })
    }
}
