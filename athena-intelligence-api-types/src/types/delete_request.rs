pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Request for delete (body + query parameters)
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DeleteRequest {
    /// Set to true, with expected_rows, to delete all rows (both are required when no filters are provided)
    #[serde(skip)]
    pub force: Option<bool>,
    /// How many rows the table has. Only for a request with force=true and no filters, which runs only when this is the exact count
    #[serde(skip)]
    pub expected_rows: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<DeleteDataRequest>,
}

impl DeleteRequest {
    pub fn builder() -> DeleteRequestBuilder {
        <DeleteRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DeleteRequestBuilder {
    force: Option<bool>,
    expected_rows: Option<i64>,
    body: Option<DeleteDataRequest>,
}

impl DeleteRequestBuilder {
    pub fn force(mut self, value: bool) -> Self {
        self.force = Some(value);
        self
    }

    pub fn expected_rows(mut self, value: i64) -> Self {
        self.expected_rows = Some(value);
        self
    }

    pub fn body(mut self, value: DeleteDataRequest) -> Self {
        self.body = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DeleteRequest`].
    pub fn build(self) -> Result<DeleteRequest, BuildError> {
        Ok(DeleteRequest {
            force: self.force,
            expected_rows: self.expected_rows,
            body: self.body,
        })
    }
}

