pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SemanticModelQueryRequestIn {
    /// Optional dimension identifiers for grouping
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<Vec<String>>,
    /// Optional filters
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<HashMap<String, serde_json::Value>>>,
    /// Maximum rows to return (1-5000, default 100). When the result was cut at this limit the response sets "truncated": true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// List of measure identifiers, e.g. ["orders.total_revenue"]
    #[serde(default)]
    pub measures: Vec<String>,
    /// Optional ordering as [member, direction] pairs applied before "limit", e.g. [["orders.count", "desc"]] for a server-side top-N. Direction must be "asc" or "desc". Entries may also be given as {"member": "orders.count", "direction": "desc"} objects.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<Vec<SemanticModelQueryRequestInOrderItem>>,
    /// Optional Cube time dimension configs, e.g. [{"dimension": "orders.created_at", "granularity": "month", "dateRange": ["2026-01-01", "2026-06-30"]}]. The camelCase spelling "timeDimensions" (Cube's own, and the one the rest of Athena uses) is accepted as well.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_dimensions: Option<Vec<HashMap<String, serde_json::Value>>>,
    /// A tz database name (e.g. "America/New_York") whose calendar says which day today is, for date ranges in words. The range is still the UTC days it names. With this or "week_start", words such as "this week", "last 7 days" and "from 6 days ago to now" are read into dates, and a word that cannot be read is refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// The day a week begins on for date ranges in words. Monday when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub week_start: Option<SemanticModelQueryRequestInWeekStart>,
}

impl SemanticModelQueryRequestIn {
    pub fn builder() -> SemanticModelQueryRequestInBuilder {
        <SemanticModelQueryRequestInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SemanticModelQueryRequestInBuilder {
    dimensions: Option<Vec<String>>,
    filters: Option<Vec<HashMap<String, serde_json::Value>>>,
    limit: Option<i64>,
    measures: Option<Vec<String>>,
    order: Option<Vec<SemanticModelQueryRequestInOrderItem>>,
    time_dimensions: Option<Vec<HashMap<String, serde_json::Value>>>,
    time_zone: Option<String>,
    week_start: Option<SemanticModelQueryRequestInWeekStart>,
}

impl SemanticModelQueryRequestInBuilder {
    pub fn dimensions(mut self, value: Vec<String>) -> Self {
        self.dimensions = Some(value);
        self
    }

    pub fn filters(mut self, value: Vec<HashMap<String, serde_json::Value>>) -> Self {
        self.filters = Some(value);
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

    pub fn order(mut self, value: Vec<SemanticModelQueryRequestInOrderItem>) -> Self {
        self.order = Some(value);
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

    pub fn week_start(mut self, value: SemanticModelQueryRequestInWeekStart) -> Self {
        self.week_start = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SemanticModelQueryRequestIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`measures`](SemanticModelQueryRequestInBuilder::measures)
    pub fn build(self) -> Result<SemanticModelQueryRequestIn, BuildError> {
        Ok(SemanticModelQueryRequestIn {
            dimensions: self.dimensions,
            filters: self.filters,
            limit: self.limit,
            measures: self.measures.ok_or_else(|| BuildError::missing_field("measures"))?,
            order: self.order,
            time_dimensions: self.time_dimensions,
            time_zone: self.time_zone,
            week_start: self.week_start,
        })
    }
}

