pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GridRunIn {
    /// How hard to look: `quick`, `standard` or `thorough`. Deeper finds more and is surer, takes longer and costs more.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<GridRunInDepth>,
    /// `find`: look for new rows, check them against the criteria and answer the columns of those that may meet them. `fill`: answer for rows the Grid has.
    pub kind: GridRunInKind,
    /// With `fill`: leave alone what has an answer to the question as it is worded now. A person's own answer is never asked again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_missing: Option<bool>,
    /// With `fill`: the criteria and columns to answer. All of them when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question_ids: Option<Vec<String>>,
    /// With `fill`: the rows. Every row when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row_ids: Option<Vec<String>>,
    /// With `find`: how many rows that meet every criterion to look for. 25 when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<i64>,
}

impl GridRunIn {
    pub fn builder() -> GridRunInBuilder {
        <GridRunInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridRunInBuilder {
    depth: Option<GridRunInDepth>,
    kind: Option<GridRunInKind>,
    only_missing: Option<bool>,
    question_ids: Option<Vec<String>>,
    row_ids: Option<Vec<String>>,
    target: Option<i64>,
}

impl GridRunInBuilder {
    pub fn depth(mut self, value: GridRunInDepth) -> Self {
        self.depth = Some(value);
        self
    }

    pub fn kind(mut self, value: GridRunInKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn only_missing(mut self, value: bool) -> Self {
        self.only_missing = Some(value);
        self
    }

    pub fn question_ids(mut self, value: Vec<String>) -> Self {
        self.question_ids = Some(value);
        self
    }

    pub fn row_ids(mut self, value: Vec<String>) -> Self {
        self.row_ids = Some(value);
        self
    }

    pub fn target(mut self, value: i64) -> Self {
        self.target = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridRunIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](GridRunInBuilder::kind)
    pub fn build(self) -> Result<GridRunIn, BuildError> {
        Ok(GridRunIn {
            depth: self.depth,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            only_missing: self.only_missing,
            question_ids: self.question_ids,
            row_ids: self.row_ids,
            target: self.target,
        })
    }
}

