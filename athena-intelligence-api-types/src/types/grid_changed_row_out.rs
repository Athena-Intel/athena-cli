pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GridChangedRowOut {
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
    /// Whether the Grid no longer shows it: a person took it out, or the run that found it didn't keep it.
    #[serde(default)]
    pub gone: bool,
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

impl GridChangedRowOut {
    pub fn builder() -> GridChangedRowOutBuilder {
        <GridChangedRowOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridChangedRowOutBuilder {
    answers: Option<Vec<GridAnswerOut>>,
    description: Option<String>,
    facts: Option<HashMap<String, serde_json::Value>>,
    found_by_run_id: Option<String>,
    gone: Option<bool>,
    id: Option<String>,
    position: Option<i64>,
    title: Option<String>,
    url: Option<String>,
}

impl GridChangedRowOutBuilder {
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

    pub fn gone(mut self, value: bool) -> Self {
        self.gone = Some(value);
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

    /// Consumes the builder and constructs a [`GridChangedRowOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`answers`](GridChangedRowOutBuilder::answers)
    /// - [`gone`](GridChangedRowOutBuilder::gone)
    /// - [`id`](GridChangedRowOutBuilder::id)
    /// - [`position`](GridChangedRowOutBuilder::position)
    /// - [`title`](GridChangedRowOutBuilder::title)
    pub fn build(self) -> Result<GridChangedRowOut, BuildError> {
        Ok(GridChangedRowOut {
            answers: self.answers.ok_or_else(|| BuildError::missing_field("answers"))?,
            description: self.description,
            facts: self.facts,
            found_by_run_id: self.found_by_run_id,
            gone: self.gone.ok_or_else(|| BuildError::missing_field("gone"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            position: self.position.ok_or_else(|| BuildError::missing_field("position"))?,
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
            url: self.url,
        })
    }
}
