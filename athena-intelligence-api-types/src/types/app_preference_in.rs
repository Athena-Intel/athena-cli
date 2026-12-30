pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One key to set.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AppPreferenceIn {
    /// When the person made the change, as an ISO 8601 time (read as UTC without an offset). Left out, or later than the server's clock, it counts as now. A key whose stored change is the same or newer is left as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changed_at: Option<DateTime<FixedOffset>>,
    pub value: serde_json::Value,
}

impl AppPreferenceIn {
    pub fn builder() -> AppPreferenceInBuilder {
        <AppPreferenceInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AppPreferenceInBuilder {
    changed_at: Option<DateTime<FixedOffset>>,
    value: Option<serde_json::Value>,
}

impl AppPreferenceInBuilder {
    pub fn changed_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.changed_at = Some(value);
        self
    }

    pub fn value(mut self, value: serde_json::Value) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AppPreferenceIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`value`](AppPreferenceInBuilder::value)
    pub fn build(self) -> Result<AppPreferenceIn, BuildError> {
        Ok(AppPreferenceIn {
            changed_at: self.changed_at,
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
