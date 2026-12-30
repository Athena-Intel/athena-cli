pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SheetOperationResponse {
    /// The ID of the spreadsheet asset
    #[serde(default)]
    pub asset_id: String,
    /// How many citations were stored with the values, each with all it carried (its quote and highlight region included). Only `range/update` sets it, and only when the request carried `citations`: compare `citations_stored` plus `citations_stored_as_link_only` with the number of citations sent. Absent means the request carried none, or the server does not take citations on this route. Citations not stored are named in `warnings` ('citations_not_written: ...', or 'citations_pending: ...' for citations that are attached by themselves within minutes).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub citations_stored: Option<i64>,
    /// How many citations were stored as their link alone, without the quote and highlight region they carried: this deployment cannot seal them to their source ('citation_quotes_not_kept: ...' in `warnings`). Not counted in `citations_stored`. Set with `citations_stored`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub citations_stored_as_link_only: Option<i64>,
    /// Success message or error description
    #[serde(default)]
    pub message: String,
    /// ID of the newly created sheet when the operation creates one (e.g. duplicate). For rnc-engine sheets this is the engine-assigned id, which may differ from a requested new_sheet_id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_sheet_id: Option<i64>,
    /// Whether the operation was successful
    #[serde(default)]
    pub success: bool,
    /// Things the caller should know about an operation that succeeded. Each entry starts with a stable code and a colon, e.g. 'formula_dependents_not_recalculated: ...' when a write, a clear or a delete landed on a workbook past the calculation engine's size caps, so formulas that depend on the changed cells kept their previous values until they are next read. Absent when there is nothing to report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warnings: Option<Vec<String>>,
}

impl SheetOperationResponse {
    pub fn builder() -> SheetOperationResponseBuilder {
        <SheetOperationResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SheetOperationResponseBuilder {
    asset_id: Option<String>,
    citations_stored: Option<i64>,
    citations_stored_as_link_only: Option<i64>,
    message: Option<String>,
    new_sheet_id: Option<i64>,
    success: Option<bool>,
    warnings: Option<Vec<String>>,
}

impl SheetOperationResponseBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn citations_stored(mut self, value: i64) -> Self {
        self.citations_stored = Some(value);
        self
    }

    pub fn citations_stored_as_link_only(mut self, value: i64) -> Self {
        self.citations_stored_as_link_only = Some(value);
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn new_sheet_id(mut self, value: i64) -> Self {
        self.new_sheet_id = Some(value);
        self
    }

    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    pub fn warnings(mut self, value: Vec<String>) -> Self {
        self.warnings = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SheetOperationResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](SheetOperationResponseBuilder::asset_id)
    /// - [`message`](SheetOperationResponseBuilder::message)
    /// - [`success`](SheetOperationResponseBuilder::success)
    pub fn build(self) -> Result<SheetOperationResponse, BuildError> {
        Ok(SheetOperationResponse {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            citations_stored: self.citations_stored,
            citations_stored_as_link_only: self.citations_stored_as_link_only,
            message: self.message.ok_or_else(|| BuildError::missing_field("message"))?,
            new_sheet_id: self.new_sheet_id,
            success: self.success.ok_or_else(|| BuildError::missing_field("success"))?,
            warnings: self.warnings,
        })
    }
}
