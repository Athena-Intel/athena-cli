pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The caller's open of an asset, after it was recorded.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct RecordOpenResponseOut {
    /// The asset the caller opened.
    #[serde(default)]
    pub asset_id: String,
    /// When the caller last opened the asset, after this call.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_opened_at: Option<DateTime<FixedOffset>>,
    /// Whether this call recorded the open. An open within five minutes of the caller's last one of the same asset is not recorded again.
    #[serde(default)]
    pub recorded: bool,
}

impl RecordOpenResponseOut {
    pub fn builder() -> RecordOpenResponseOutBuilder {
        <RecordOpenResponseOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RecordOpenResponseOutBuilder {
    asset_id: Option<String>,
    last_opened_at: Option<DateTime<FixedOffset>>,
    recorded: Option<bool>,
}

impl RecordOpenResponseOutBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn last_opened_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.last_opened_at = Some(value);
        self
    }

    pub fn recorded(mut self, value: bool) -> Self {
        self.recorded = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RecordOpenResponseOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](RecordOpenResponseOutBuilder::asset_id)
    /// - [`recorded`](RecordOpenResponseOutBuilder::recorded)
    pub fn build(self) -> Result<RecordOpenResponseOut, BuildError> {
        Ok(RecordOpenResponseOut {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            last_opened_at: self.last_opened_at,
            recorded: self.recorded.ok_or_else(|| BuildError::missing_field("recorded"))?,
        })
    }
}
