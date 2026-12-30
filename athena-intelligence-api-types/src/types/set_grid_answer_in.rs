pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SetGridAnswerIn {
    /// Why, for the people who read it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The answer, in the column's format; for a criterion, its verdict: `met`, `partly`, `not_met` or `could_not_tell`. Null says that the cell is meant to be empty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<SetGridAnswerInValue>,
}

impl SetGridAnswerIn {
    pub fn builder() -> SetGridAnswerInBuilder {
        <SetGridAnswerInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetGridAnswerInBuilder {
    note: Option<String>,
    value: Option<SetGridAnswerInValue>,
}

impl SetGridAnswerInBuilder {
    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    pub fn value(mut self, value: SetGridAnswerInValue) -> Self {
        self.value = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetGridAnswerIn`].
    pub fn build(self) -> Result<SetGridAnswerIn, BuildError> {
        Ok(SetGridAnswerIn {
            note: self.note,
            value: self.value,
        })
    }
}

