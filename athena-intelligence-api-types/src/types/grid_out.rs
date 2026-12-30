pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GridOut {
    /// The Grid's asset id.
    #[serde(default)]
    pub asset_id: String,
    /// Whether you may change the Grid.
    #[serde(default)]
    pub can_edit: bool,
    /// The number of the Grid's last change to its rows, answers or runs. Send it as `since` to read what changed after it.
    #[serde(default)]
    pub change: i64,
    /// What is asked about each row, in order.
    #[serde(default)]
    pub columns: Vec<GridColumnOut>,
    /// How many rows it holds.
    #[serde(default)]
    pub counts: GridCountsOut,
    /// What each row is checked against, in order.
    #[serde(default)]
    pub criteria: Vec<GridCriterionOut>,
    /// What the Grid looks for. Empty until somebody says.
    #[serde(default)]
    pub question: String,
    /// What one row is. `other` for anything the first four are not.
    pub row_kind: GridOutRowKind,
    /// Your own word for one row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row_noun: Option<String>,
    /// Its latest runs, newest first.
    #[serde(default)]
    pub runs: Vec<GridRunOut>,
    /// Why nobody can start a run in this Grid now, in a sentence for the person. Null when runs are on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runs_off_because: Option<String>,
    /// The Grid's title.
    #[serde(default)]
    pub title: String,
}

impl GridOut {
    pub fn builder() -> GridOutBuilder {
        <GridOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridOutBuilder {
    asset_id: Option<String>,
    can_edit: Option<bool>,
    change: Option<i64>,
    columns: Option<Vec<GridColumnOut>>,
    counts: Option<GridCountsOut>,
    criteria: Option<Vec<GridCriterionOut>>,
    question: Option<String>,
    row_kind: Option<GridOutRowKind>,
    row_noun: Option<String>,
    runs: Option<Vec<GridRunOut>>,
    runs_off_because: Option<String>,
    title: Option<String>,
}

impl GridOutBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn can_edit(mut self, value: bool) -> Self {
        self.can_edit = Some(value);
        self
    }

    pub fn change(mut self, value: i64) -> Self {
        self.change = Some(value);
        self
    }

    pub fn columns(mut self, value: Vec<GridColumnOut>) -> Self {
        self.columns = Some(value);
        self
    }

    pub fn counts(mut self, value: GridCountsOut) -> Self {
        self.counts = Some(value);
        self
    }

    pub fn criteria(mut self, value: Vec<GridCriterionOut>) -> Self {
        self.criteria = Some(value);
        self
    }

    pub fn question(mut self, value: impl Into<String>) -> Self {
        self.question = Some(value.into());
        self
    }

    pub fn row_kind(mut self, value: GridOutRowKind) -> Self {
        self.row_kind = Some(value);
        self
    }

    pub fn row_noun(mut self, value: impl Into<String>) -> Self {
        self.row_noun = Some(value.into());
        self
    }

    pub fn runs(mut self, value: Vec<GridRunOut>) -> Self {
        self.runs = Some(value);
        self
    }

    pub fn runs_off_because(mut self, value: impl Into<String>) -> Self {
        self.runs_off_because = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GridOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](GridOutBuilder::asset_id)
    /// - [`can_edit`](GridOutBuilder::can_edit)
    /// - [`change`](GridOutBuilder::change)
    /// - [`columns`](GridOutBuilder::columns)
    /// - [`counts`](GridOutBuilder::counts)
    /// - [`criteria`](GridOutBuilder::criteria)
    /// - [`question`](GridOutBuilder::question)
    /// - [`row_kind`](GridOutBuilder::row_kind)
    /// - [`runs`](GridOutBuilder::runs)
    /// - [`title`](GridOutBuilder::title)
    pub fn build(self) -> Result<GridOut, BuildError> {
        Ok(GridOut {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            can_edit: self.can_edit.ok_or_else(|| BuildError::missing_field("can_edit"))?,
            change: self.change.ok_or_else(|| BuildError::missing_field("change"))?,
            columns: self.columns.ok_or_else(|| BuildError::missing_field("columns"))?,
            counts: self.counts.ok_or_else(|| BuildError::missing_field("counts"))?,
            criteria: self.criteria.ok_or_else(|| BuildError::missing_field("criteria"))?,
            question: self.question.ok_or_else(|| BuildError::missing_field("question"))?,
            row_kind: self.row_kind.ok_or_else(|| BuildError::missing_field("row_kind"))?,
            row_noun: self.row_noun,
            runs: self.runs.ok_or_else(|| BuildError::missing_field("runs"))?,
            runs_off_because: self.runs_off_because,
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
