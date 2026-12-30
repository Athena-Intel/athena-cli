pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SemanticModelExportRequestIn {
    /// The headings and rows of an XLSX as an Excel table
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_table: Option<bool>,
    /// The file's columns, in order. Omitted: every dimension, time dimension and measure, headed by the model's own titles.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<Vec<SemanticModelExportColumnIn>>,
    /// Optional dimension identifiers for grouping
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<Vec<String>>,
    /// Optional filters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<HashMap<String, serde_json::Value>>>,
    /// The file to write
    pub format: SemanticModelExportRequestInFormat,
    /// Maximum rows to write (1-150000). When the result was cut at this limit the response header "X-Athena-Truncated" is "true".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// List of measure identifiers, e.g. ["orders.total_revenue"]
    #[serde(default)]
    pub measures: Vec<String>,
    /// Optional ordering as [member, direction] pairs applied before "limit", e.g. [["orders.count", "desc"]] for a server-side top-N. Direction must be "asc" or "desc". Entries may also be given as {"member": "orders.count", "direction": "desc"} objects.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<Vec<SemanticModelExportRequestInOrderItem>>,
    /// Rows before the headings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows_above: Option<Vec<SemanticModelExportRowIn>>,
    /// Rows after the data
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rows_below: Option<Vec<SemanticModelExportRowIn>>,
    /// The XLSX sheet's name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheet_name: Option<String>,
    /// Optional Cube time dimension configs, e.g. [{"dimension": "orders.created_at", "granularity": "month", "dateRange": ["2026-01-01", "2026-06-30"]}]. The camelCase spelling "timeDimensions" (Cube's own, and the one the rest of Athena uses) is accepted as well.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_dimensions: Option<Vec<HashMap<String, serde_json::Value>>>,
    /// A tz database name (e.g. "America/New_York") whose calendar says which day today is, for date ranges in words. The range is still the UTC days it names. With this or "week_start", words such as "this week", "last 7 days" and "from 6 days ago to now" are read into dates, and a word that cannot be read is refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// The day a week begins on for date ranges in words. Monday when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week_start: Option<SemanticModelExportRequestInWeekStart>,
}

impl SemanticModelExportRequestIn {
    pub fn builder() -> SemanticModelExportRequestInBuilder {
        <SemanticModelExportRequestInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SemanticModelExportRequestInBuilder {
    as_table: Option<bool>,
    columns: Option<Vec<SemanticModelExportColumnIn>>,
    dimensions: Option<Vec<String>>,
    filters: Option<Vec<HashMap<String, serde_json::Value>>>,
    format: Option<SemanticModelExportRequestInFormat>,
    limit: Option<i64>,
    measures: Option<Vec<String>>,
    order: Option<Vec<SemanticModelExportRequestInOrderItem>>,
    rows_above: Option<Vec<SemanticModelExportRowIn>>,
    rows_below: Option<Vec<SemanticModelExportRowIn>>,
    sheet_name: Option<String>,
    time_dimensions: Option<Vec<HashMap<String, serde_json::Value>>>,
    time_zone: Option<String>,
    week_start: Option<SemanticModelExportRequestInWeekStart>,
}

impl SemanticModelExportRequestInBuilder {
    pub fn as_table(mut self, value: bool) -> Self {
        self.as_table = Some(value);
        self
    }

    pub fn columns(mut self, value: Vec<SemanticModelExportColumnIn>) -> Self {
        self.columns = Some(value);
        self
    }

    pub fn dimensions(mut self, value: Vec<String>) -> Self {
        self.dimensions = Some(value);
        self
    }

    pub fn filters(mut self, value: Vec<HashMap<String, serde_json::Value>>) -> Self {
        self.filters = Some(value);
        self
    }

    pub fn format(mut self, value: SemanticModelExportRequestInFormat) -> Self {
        self.format = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn measures(mut self, value: Vec<String>) -> Self {
        self.measures = Some(value);
        self
    }

    pub fn order(mut self, value: Vec<SemanticModelExportRequestInOrderItem>) -> Self {
        self.order = Some(value);
        self
    }

    pub fn rows_above(mut self, value: Vec<SemanticModelExportRowIn>) -> Self {
        self.rows_above = Some(value);
        self
    }

    pub fn rows_below(mut self, value: Vec<SemanticModelExportRowIn>) -> Self {
        self.rows_below = Some(value);
        self
    }

    pub fn sheet_name(mut self, value: impl Into<String>) -> Self {
        self.sheet_name = Some(value.into());
        self
    }

    pub fn time_dimensions(mut self, value: Vec<HashMap<String, serde_json::Value>>) -> Self {
        self.time_dimensions = Some(value);
        self
    }

    pub fn time_zone(mut self, value: impl Into<String>) -> Self {
        self.time_zone = Some(value.into());
        self
    }

    pub fn week_start(mut self, value: SemanticModelExportRequestInWeekStart) -> Self {
        self.week_start = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SemanticModelExportRequestIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`format`](SemanticModelExportRequestInBuilder::format)
    /// - [`measures`](SemanticModelExportRequestInBuilder::measures)
    pub fn build(self) -> Result<SemanticModelExportRequestIn, BuildError> {
        Ok(SemanticModelExportRequestIn {
            as_table: self.as_table,
            columns: self.columns,
            dimensions: self.dimensions,
            filters: self.filters,
            format: self.format.ok_or_else(|| BuildError::missing_field("format"))?,
            limit: self.limit,
            measures: self.measures.ok_or_else(|| BuildError::missing_field("measures"))?,
            order: self.order,
            rows_above: self.rows_above,
            rows_below: self.rows_below,
            sheet_name: self.sheet_name,
            time_dimensions: self.time_dimensions,
            time_zone: self.time_zone,
            week_start: self.week_start,
        })
    }
}

