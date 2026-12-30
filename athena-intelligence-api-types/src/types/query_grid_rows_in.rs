pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryGridRowsIn {
    /// Names of what the search service says of a row, as `get_row` answers them in `facts`, to send with each row. Left out, none is sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facts: Option<Vec<String>>,
    /// Only rows that fit every one of these.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<GridRowFilterIn>>,
    /// The most rows to answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Only rows that meet every criterion, that miss one, or that wait to be checked. Empty for all.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matches: Option<Vec<QueryGridRowsInMatchesItem>>,
    /// How many rows to skip.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i64>,
    /// Only rows with these words, in the row or an answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    /// The order. Left out, the order they were found in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort: Option<GridRowSortIn>,
}

impl QueryGridRowsIn {
    pub fn builder() -> QueryGridRowsInBuilder {
        <QueryGridRowsInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryGridRowsInBuilder {
    facts: Option<Vec<String>>,
    filters: Option<Vec<GridRowFilterIn>>,
    limit: Option<i64>,
    matches: Option<Vec<QueryGridRowsInMatchesItem>>,
    offset: Option<i64>,
    search: Option<String>,
    sort: Option<GridRowSortIn>,
}

impl QueryGridRowsInBuilder {
    pub fn facts(mut self, value: Vec<String>) -> Self {
        self.facts = Some(value);
        self
    }

    pub fn filters(mut self, value: Vec<GridRowFilterIn>) -> Self {
        self.filters = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn matches(mut self, value: Vec<QueryGridRowsInMatchesItem>) -> Self {
        self.matches = Some(value);
        self
    }

    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    pub fn search(mut self, value: impl Into<String>) -> Self {
        self.search = Some(value.into());
        self
    }

    pub fn sort(mut self, value: GridRowSortIn) -> Self {
        self.sort = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryGridRowsIn`].
    pub fn build(self) -> Result<QueryGridRowsIn, BuildError> {
        Ok(QueryGridRowsIn {
            facts: self.facts,
            filters: self.filters,
            limit: self.limit,
            matches: self.matches,
            offset: self.offset,
            search: self.search,
            sort: self.sort,
        })
    }
}

