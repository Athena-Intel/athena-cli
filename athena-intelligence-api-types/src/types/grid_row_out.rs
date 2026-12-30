pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GridRowOut {
    /// What was answered for it. A question not in it wasn't asked.
    #[serde(default)]
    pub answers: Vec<GridAnswerOut>,
    /// What it is, in a sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// What the search service says of it, of the `facts` the request names; `get_row` answers them all. Null where it says none of them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facts: Option<HashMap<String, serde_json::Value>>,
    /// The run that found it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found_by_run_id: Option<String>,
    /// The row's id.
    #[serde(default)]
    pub id: String,
    /// Its place in the order rows were found.
    #[serde(default)]
    pub position: i64,
    /// What was found.
    #[serde(default)]
    pub title: String,
    /// Its own page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl GridRowOut {
    pub fn builder() -> GridRowOutBuilder {
        <GridRowOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridRowOutBuilder {
    answers: Option<Vec<GridAnswerOut>>,
    description: Option<String>,
    facts: Option<HashMap<String, serde_json::Value>>,
    found_by_run_id: Option<String>,
    id: Option<String>,
    position: Option<i64>,
    title: Option<String>,
    url: Option<String>,
}

impl GridRowOutBuilder {
    pub fn answers(mut self, value: Vec<GridAnswerOut>) -> Self {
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

    pub fn found_by_run_id(mut self, value: impl Into<String>) -> Self {
        self.found_by_run_id = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn position(mut self, value: i64) -> Self {
        self.position = Some(value);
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

    /// Consumes the builder and constructs a [`GridRowOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`answers`](GridRowOutBuilder::answers)
    /// - [`id`](GridRowOutBuilder::id)
    /// - [`position`](GridRowOutBuilder::position)
    /// - [`title`](GridRowOutBuilder::title)
    pub fn build(self) -> Result<GridRowOut, BuildError> {
        Ok(GridRowOut {
            answers: self.answers.ok_or_else(|| BuildError::missing_field("answers"))?,
            description: self.description,
            facts: self.facts,
            found_by_run_id: self.found_by_run_id,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            position: self.position.ok_or_else(|| BuildError::missing_field("position"))?,
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
            url: self.url,
        })
    }
}
