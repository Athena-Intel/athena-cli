pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GridChangesOut {
    /// Answers that changed in other rows, by row id.
    #[serde(default)]
    pub answers: HashMap<String, Vec<GridAnswerOut>>,
    /// The number to send as `since` next time.
    #[serde(default)]
    pub change: i64,
    /// Too much changed to list here: read the rows again.
    #[serde(default)]
    pub read_again: bool,
    /// Rows that are new or changed, each with all its answers.
    #[serde(default)]
    pub rows: Vec<GridChangedRowOut>,
    /// Runs that started or moved on.
    #[serde(default)]
    pub runs: Vec<GridRunOut>,
}

impl GridChangesOut {
    pub fn builder() -> GridChangesOutBuilder {
        <GridChangesOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridChangesOutBuilder {
    answers: Option<HashMap<String, Vec<GridAnswerOut>>>,
    change: Option<i64>,
    read_again: Option<bool>,
    rows: Option<Vec<GridChangedRowOut>>,
    runs: Option<Vec<GridRunOut>>,
}

impl GridChangesOutBuilder {
    pub fn answers(mut self, value: HashMap<String, Vec<GridAnswerOut>>) -> Self {
        self.answers = Some(value);
        self
    }

    pub fn change(mut self, value: i64) -> Self {
        self.change = Some(value);
        self
    }

    pub fn read_again(mut self, value: bool) -> Self {
        self.read_again = Some(value);
        self
    }

    pub fn rows(mut self, value: Vec<GridChangedRowOut>) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn runs(mut self, value: Vec<GridRunOut>) -> Self {
        self.runs = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridChangesOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`answers`](GridChangesOutBuilder::answers)
    /// - [`change`](GridChangesOutBuilder::change)
    /// - [`read_again`](GridChangesOutBuilder::read_again)
    /// - [`rows`](GridChangesOutBuilder::rows)
    /// - [`runs`](GridChangesOutBuilder::runs)
    pub fn build(self) -> Result<GridChangesOut, BuildError> {
        Ok(GridChangesOut {
            answers: self.answers.ok_or_else(|| BuildError::missing_field("answers"))?,
            change: self.change.ok_or_else(|| BuildError::missing_field("change"))?,
            read_again: self.read_again.ok_or_else(|| BuildError::missing_field("read_again"))?,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
            runs: self.runs.ok_or_else(|| BuildError::missing_field("runs"))?,
        })
    }
}
