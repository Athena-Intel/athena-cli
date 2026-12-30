pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GridRunOut {
    /// The answers it wrote.
    #[serde(default)]
    pub answers_written: i64,
    /// Why it ended so, in a sentence for the person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub because: Option<String>,
    /// When it was started (ISO 8601).
    #[serde(default)]
    pub created_at: String,
    /// How hard to look: `quick`, `standard` or `thorough`. Deeper finds more and is surer, takes longer and costs more.
    pub depth: GridRunOutDepth,
    /// When it ended (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<String>,
    /// The run's id.
    #[serde(default)]
    pub id: String,
    /// `find`: it looks for rows. `fill`: it answers for rows.
    pub kind: GridRunOutKind,
    /// The most it may cost, in US dollars.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub most_usd: f64,
    /// The criteria and columns it answers.
    #[serde(default)]
    pub question_ids: Vec<String>,
    /// With `fill`: how many rows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row_count: Option<i64>,
    /// The rows it put in the Grid.
    #[serde(default)]
    pub rows_found: i64,
    /// With `find`: the rows it showed as it worked and then did not keep. The Grid does not show them.
    #[serde(default)]
    pub rows_left_out: i64,
    /// What it has cost so far.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub spent_usd: f64,
    /// Who started it.
    #[serde(default)]
    pub started_by_user_id: String,
    /// `stopping`: somebody asked it to stop. `limit`: it met a spending limit. However it ends, what it found stays.
    pub state: GridRunOutState,
    /// With `find`: how many rows that meet every criterion.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<i64>,
}

impl GridRunOut {
    pub fn builder() -> GridRunOutBuilder {
        <GridRunOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridRunOutBuilder {
    answers_written: Option<i64>,
    because: Option<String>,
    created_at: Option<String>,
    depth: Option<GridRunOutDepth>,
    finished_at: Option<String>,
    id: Option<String>,
    kind: Option<GridRunOutKind>,
    most_usd: Option<f64>,
    question_ids: Option<Vec<String>>,
    row_count: Option<i64>,
    rows_found: Option<i64>,
    rows_left_out: Option<i64>,
    spent_usd: Option<f64>,
    started_by_user_id: Option<String>,
    state: Option<GridRunOutState>,
    target: Option<i64>,
}

impl GridRunOutBuilder {
    pub fn answers_written(mut self, value: i64) -> Self {
        self.answers_written = Some(value);
        self
    }

    pub fn because(mut self, value: impl Into<String>) -> Self {
        self.because = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn depth(mut self, value: GridRunOutDepth) -> Self {
        self.depth = Some(value);
        self
    }

    pub fn finished_at(mut self, value: impl Into<String>) -> Self {
        self.finished_at = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn kind(mut self, value: GridRunOutKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn most_usd(mut self, value: f64) -> Self {
        self.most_usd = Some(value);
        self
    }

    pub fn question_ids(mut self, value: Vec<String>) -> Self {
        self.question_ids = Some(value);
        self
    }

    pub fn row_count(mut self, value: i64) -> Self {
        self.row_count = Some(value);
        self
    }

    pub fn rows_found(mut self, value: i64) -> Self {
        self.rows_found = Some(value);
        self
    }

    pub fn rows_left_out(mut self, value: i64) -> Self {
        self.rows_left_out = Some(value);
        self
    }

    pub fn spent_usd(mut self, value: f64) -> Self {
        self.spent_usd = Some(value);
        self
    }

    pub fn started_by_user_id(mut self, value: impl Into<String>) -> Self {
        self.started_by_user_id = Some(value.into());
        self
    }

    pub fn state(mut self, value: GridRunOutState) -> Self {
        self.state = Some(value);
        self
    }

    pub fn target(mut self, value: i64) -> Self {
        self.target = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridRunOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`answers_written`](GridRunOutBuilder::answers_written)
    /// - [`created_at`](GridRunOutBuilder::created_at)
    /// - [`depth`](GridRunOutBuilder::depth)
    /// - [`id`](GridRunOutBuilder::id)
    /// - [`kind`](GridRunOutBuilder::kind)
    /// - [`most_usd`](GridRunOutBuilder::most_usd)
    /// - [`question_ids`](GridRunOutBuilder::question_ids)
    /// - [`rows_found`](GridRunOutBuilder::rows_found)
    /// - [`rows_left_out`](GridRunOutBuilder::rows_left_out)
    /// - [`spent_usd`](GridRunOutBuilder::spent_usd)
    /// - [`started_by_user_id`](GridRunOutBuilder::started_by_user_id)
    /// - [`state`](GridRunOutBuilder::state)
    pub fn build(self) -> Result<GridRunOut, BuildError> {
        Ok(GridRunOut {
            answers_written: self.answers_written.ok_or_else(|| BuildError::missing_field("answers_written"))?,
            because: self.because,
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            depth: self.depth.ok_or_else(|| BuildError::missing_field("depth"))?,
            finished_at: self.finished_at,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            most_usd: self.most_usd.ok_or_else(|| BuildError::missing_field("most_usd"))?,
            question_ids: self.question_ids.ok_or_else(|| BuildError::missing_field("question_ids"))?,
            row_count: self.row_count,
            rows_found: self.rows_found.ok_or_else(|| BuildError::missing_field("rows_found"))?,
            rows_left_out: self.rows_left_out.ok_or_else(|| BuildError::missing_field("rows_left_out"))?,
            spent_usd: self.spent_usd.ok_or_else(|| BuildError::missing_field("spent_usd"))?,
            started_by_user_id: self.started_by_user_id.ok_or_else(|| BuildError::missing_field("started_by_user_id"))?,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
            target: self.target,
        })
    }
}
