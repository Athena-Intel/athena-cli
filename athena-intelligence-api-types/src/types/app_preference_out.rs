pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One key the person has set in the app.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AppPreferenceOut {
    /// When the person made the change (UTC).
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub changed_at: DateTime<FixedOffset>,
    pub value: serde_json::Value,
}

impl AppPreferenceOut {
    pub fn builder() -> AppPreferenceOutBuilder {
        <AppPreferenceOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AppPreferenceOutBuilder {
    changed_at: Option<DateTime<FixedOffset>>,
    value: Option<serde_json::Value>,
}

impl AppPreferenceOutBuilder {
    pub fn changed_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.changed_at = Some(value);
        self
    }

    pub fn value(mut self, value: serde_json::Value) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AppPreferenceOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`changed_at`](AppPreferenceOutBuilder::changed_at)
    /// - [`value`](AppPreferenceOutBuilder::value)
    pub fn build(self) -> Result<AppPreferenceOut, BuildError> {
        Ok(AppPreferenceOut {
            changed_at: self.changed_at.ok_or_else(|| BuildError::missing_field("changed_at"))?,
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
        })
    }
}
