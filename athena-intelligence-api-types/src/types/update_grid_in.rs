pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateGridIn {
    /// The columns to add or change. The others stay as they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<Vec<GridColumnIn>>,
    /// The criteria to add or change. The others stay as they are.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub criteria: Option<Vec<GridCriterionIn>>,
    /// What to look for, in your own words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    /// Criteria and columns to delete, by id. Their answers are kept and no longer shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove: Option<Vec<String>>,
    /// What one row is. `other` for anything the first four are not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row_kind: Option<UpdateGridInRowKind>,
    /// Your own word for one row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row_noun: Option<String>,
}

impl UpdateGridIn {
    pub fn builder() -> UpdateGridInBuilder {
        <UpdateGridInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateGridInBuilder {
    columns: Option<Vec<GridColumnIn>>,
    criteria: Option<Vec<GridCriterionIn>>,
    question: Option<String>,
    remove: Option<Vec<String>>,
    row_kind: Option<UpdateGridInRowKind>,
    row_noun: Option<String>,
}

impl UpdateGridInBuilder {
    pub fn columns(mut self, value: Vec<GridColumnIn>) -> Self {
        self.columns = Some(value);
        self
    }

    pub fn criteria(mut self, value: Vec<GridCriterionIn>) -> Self {
        self.criteria = Some(value);
        self
    }

    pub fn question(mut self, value: impl Into<String>) -> Self {
        self.question = Some(value.into());
        self
    }

    pub fn remove(mut self, value: Vec<String>) -> Self {
        self.remove = Some(value);
        self
    }

    pub fn row_kind(mut self, value: UpdateGridInRowKind) -> Self {
        self.row_kind = Some(value);
        self
    }

    pub fn row_noun(mut self, value: impl Into<String>) -> Self {
        self.row_noun = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateGridIn`].
    pub fn build(self) -> Result<UpdateGridIn, BuildError> {
        Ok(UpdateGridIn {
            columns: self.columns,
            criteria: self.criteria,
            question: self.question,
            remove: self.remove,
            row_kind: self.row_kind,
            row_noun: self.row_noun,
        })
    }
}

