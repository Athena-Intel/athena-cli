pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Response for direct SQL execution.
/// 
/// For SELECT queries, ``columns`` and ``rows`` are populated.
/// For non-SELECT statements (DDL/DML), ``statuses`` is populated.
/// With several statements all of these are the last one's, and ``notes``
/// says so.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DatabaseSqlResponse {
    /// Column names (populated for SELECT queries)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<Vec<String>>,
    /// Sentences about what this response does not show, for a request that held several statements: that only the last one's result is here, and that a transaction left open was rolled back. Absent for a single statement.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<Vec<String>>,
    /// Row data as objects (populated for SELECT queries)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows: Option<Vec<HashMap<String, serde_json::Value>>>,
    /// Execution statuses (populated for non-SELECT statements)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statuses: Option<Vec<String>>,
}

impl DatabaseSqlResponse {
    pub fn builder() -> DatabaseSqlResponseBuilder {
        <DatabaseSqlResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DatabaseSqlResponseBuilder {
    columns: Option<Vec<String>>,
    notes: Option<Vec<String>>,
    rows: Option<Vec<HashMap<String, serde_json::Value>>>,
    statuses: Option<Vec<String>>,
}

impl DatabaseSqlResponseBuilder {
    pub fn columns(mut self, value: Vec<String>) -> Self {
        self.columns = Some(value);
        self
    }

    pub fn notes(mut self, value: Vec<String>) -> Self {
        self.notes = Some(value);
        self
    }

    pub fn rows(mut self, value: Vec<HashMap<String, serde_json::Value>>) -> Self {
        self.rows = Some(value);
        self
    }

    pub fn statuses(mut self, value: Vec<String>) -> Self {
        self.statuses = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DatabaseSqlResponse`].
    pub fn build(self) -> Result<DatabaseSqlResponse, BuildError> {
        Ok(DatabaseSqlResponse {
            columns: self.columns,
            notes: self.notes,
            rows: self.rows,
            statuses: self.statuses,
        })
    }
}
