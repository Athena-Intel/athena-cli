pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GridRowDetailOut {
    /// What was answered for it, with why and where from.
    #[serde(default)]
    pub answers: Vec<GridAnswerDetailOut>,
    /// What it is, in a sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// What the search service itself knows of it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facts: Option<HashMap<String, serde_json::Value>>,
    /// The service that says `facts`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facts_from: Option<String>,
    /// When it was found (ISO 8601).
    #[serde(default)]
    pub found_at: String,
    /// The run that found it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found_by_run_id: Option<String>,
    /// The row's id.
    #[serde(default)]
    pub id: String,
    /// What was found.
    #[serde(default)]
    pub title: String,
    /// Its own page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl GridRowDetailOut {
    pub fn builder() -> GridRowDetailOutBuilder {
        <GridRowDetailOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridRowDetailOutBuilder {
    answers: Option<Vec<GridAnswerDetailOut>>,
    description: Option<String>,
    facts: Option<HashMap<String, serde_json::Value>>,
    facts_from: Option<String>,
    found_at: Option<String>,
    found_by_run_id: Option<String>,
    id: Option<String>,
    title: Option<String>,
    url: Option<String>,
}

impl GridRowDetailOutBuilder {
    pub fn answers(mut self, value: Vec<GridAnswerDetailOut>) -> Self {
        self.answers = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn facts(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.facts = Some(value);
        self
    }

    pub fn facts_from(mut self, value: impl Into<String>) -> Self {
        self.facts_from = Some(value.into());
        self
    }

    pub fn found_at(mut self, value: impl Into<String>) -> Self {
        self.found_at = Some(value.into());
        self
    }

    pub fn found_by_run_id(mut self, value: impl Into<String>) -> Self {
        self.found_by_run_id = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GridRowDetailOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`answers`](GridRowDetailOutBuilder::answers)
    /// - [`found_at`](GridRowDetailOutBuilder::found_at)
    /// - [`id`](GridRowDetailOutBuilder::id)
    /// - [`title`](GridRowDetailOutBuilder::title)
    pub fn build(self) -> Result<GridRowDetailOut, BuildError> {
        Ok(GridRowDetailOut {
            answers: self.answers.ok_or_else(|| BuildError::missing_field("answers"))?,
            description: self.description,
            facts: self.facts,
            facts_from: self.facts_from,
            found_at: self.found_at.ok_or_else(|| BuildError::missing_field("found_at"))?,
            found_by_run_id: self.found_by_run_id,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
            url: self.url,
        })
    }
}
