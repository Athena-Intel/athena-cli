pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// One of a person's limits, and where they stand in it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PersonLimitWindowOut {
    #[serde(default)]
    pub left: i64,
    #[serde(default)]
    pub limit: i64,
    /// When it starts again (ISO 8601, UTC).
    #[serde(default)]
    pub resets_at: String,
    #[serde(default)]
    pub used: i64,
}

impl PersonLimitWindowOut {
    pub fn builder() -> PersonLimitWindowOutBuilder {
        <PersonLimitWindowOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PersonLimitWindowOutBuilder {
    left: Option<i64>,
    limit: Option<i64>,
    resets_at: Option<String>,
    used: Option<i64>,
}

impl PersonLimitWindowOutBuilder {
    pub fn left(mut self, value: i64) -> Self {
        self.left = Some(value);
        self
    }

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn resets_at(mut self, value: impl Into<String>) -> Self {
        self.resets_at = Some(value.into());
        self
    }

    pub fn used(mut self, value: i64) -> Self {
        self.used = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PersonLimitWindowOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`left`](PersonLimitWindowOutBuilder::left)
    /// - [`limit`](PersonLimitWindowOutBuilder::limit)
    /// - [`resets_at`](PersonLimitWindowOutBuilder::resets_at)
    /// - [`used`](PersonLimitWindowOutBuilder::used)
    pub fn build(self) -> Result<PersonLimitWindowOut, BuildError> {
        Ok(PersonLimitWindowOut {
            left: self.left.ok_or_else(|| BuildError::missing_field("left"))?,
            limit: self.limit.ok_or_else(|| BuildError::missing_field("limit"))?,
            resets_at: self.resets_at.ok_or_else(|| BuildError::missing_field("resets_at"))?,
            used: self.used.ok_or_else(|| BuildError::missing_field("used"))?,
        })
    }
}
