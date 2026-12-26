pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// What the caller has used and has left of one kind of counted lookup.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PersonLimitOut {
    #[serde(default)]
    pub day: PersonLimitWindowOut,
    /// What is counted: `people`, `people_web` or `work_email`.
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub month: PersonLimitWindowOut,
}

impl PersonLimitOut {
    pub fn builder() -> PersonLimitOutBuilder {
        <PersonLimitOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PersonLimitOutBuilder {
    day: Option<PersonLimitWindowOut>,
    kind: Option<String>,
    month: Option<PersonLimitWindowOut>,
}

impl PersonLimitOutBuilder {
    pub fn day(mut self, value: PersonLimitWindowOut) -> Self {
        self.day = Some(value);
        self
    }

    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }

    pub fn month(mut self, value: PersonLimitWindowOut) -> Self {
        self.month = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PersonLimitOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`day`](PersonLimitOutBuilder::day)
    /// - [`kind`](PersonLimitOutBuilder::kind)
    /// - [`month`](PersonLimitOutBuilder::month)
    pub fn build(self) -> Result<PersonLimitOut, BuildError> {
        Ok(PersonLimitOut {
            day: self.day.ok_or_else(|| BuildError::missing_field("day"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            month: self.month.ok_or_else(|| BuildError::missing_field("month"))?,
        })
    }
}
