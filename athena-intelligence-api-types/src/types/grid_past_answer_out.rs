pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GridPastAnswerOut {
    /// Whether a person had written it.
    #[serde(default)]
    pub by_person: bool,
    /// Why it said so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// When it was replaced (ISO 8601).
    #[serde(default)]
    pub replaced_at: String,
    /// The run that wrote it, when one did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    /// When it was written (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub said_at: Option<String>,
    /// The pages that said it.
    #[serde(default)]
    pub sources: Vec<GridSourceOut>,
    /// Who wrote it, when a person did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    pub value: serde_json::Value,
    /// The verdict it held.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verdict: Option<GridPastAnswerOutVerdict>,
}

impl GridPastAnswerOut {
    pub fn builder() -> GridPastAnswerOutBuilder {
        <GridPastAnswerOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridPastAnswerOutBuilder {
    by_person: Option<bool>,
    reason: Option<String>,
    replaced_at: Option<String>,
    run_id: Option<String>,
    said_at: Option<String>,
    sources: Option<Vec<GridSourceOut>>,
    user_id: Option<String>,
    value: Option<serde_json::Value>,
    verdict: Option<GridPastAnswerOutVerdict>,
}

impl GridPastAnswerOutBuilder {
    pub fn by_person(mut self, value: bool) -> Self {
        self.by_person = Some(value);
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn replaced_at(mut self, value: impl Into<String>) -> Self {
        self.replaced_at = Some(value.into());
        self
    }

    pub fn run_id(mut self, value: impl Into<String>) -> Self {
        self.run_id = Some(value.into());
        self
    }

    pub fn said_at(mut self, value: impl Into<String>) -> Self {
        self.said_at = Some(value.into());
        self
    }

    pub fn sources(mut self, value: Vec<GridSourceOut>) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn value(mut self, value: serde_json::Value) -> Self {
        self.value = Some(value);
        self
    }

    pub fn verdict(mut self, value: GridPastAnswerOutVerdict) -> Self {
        self.verdict = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridPastAnswerOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`by_person`](GridPastAnswerOutBuilder::by_person)
    /// - [`replaced_at`](GridPastAnswerOutBuilder::replaced_at)
    /// - [`sources`](GridPastAnswerOutBuilder::sources)
    /// - [`value`](GridPastAnswerOutBuilder::value)
    pub fn build(self) -> Result<GridPastAnswerOut, BuildError> {
        Ok(GridPastAnswerOut {
            by_person: self.by_person.ok_or_else(|| BuildError::missing_field("by_person"))?,
            reason: self.reason,
            replaced_at: self.replaced_at.ok_or_else(|| BuildError::missing_field("replaced_at"))?,
            run_id: self.run_id,
            said_at: self.said_at,
            sources: self.sources.ok_or_else(|| BuildError::missing_field("sources"))?,
            user_id: self.user_id,
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
            verdict: self.verdict,
        })
    }
}
