pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GridAnswerOut {
    /// Whether it was answered, even if nothing was found.
    #[serde(default)]
    pub answered: bool,
    /// Whether a run is asking it now.
    #[serde(default)]
    pub asking: bool,
    /// Whether a person wrote it. No run writes over it.
    #[serde(default)]
    pub by_person: bool,
    /// Why the last run left it empty, in a sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_because: Option<String>,
    /// The criterion or column it answers.
    #[serde(default)]
    pub question_id: String,
    /// How many pages say it.
    #[serde(default)]
    pub source_count: i64,
    pub value: serde_json::Value,
    /// With a criterion: whether the row meets it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verdict: Option<GridAnswerOutVerdict>,
    /// Names the wording asked now. An answer with another `wording_id` answered an earlier one. Null for a person's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wording_id: Option<String>,
}

impl GridAnswerOut {
    pub fn builder() -> GridAnswerOutBuilder {
        <GridAnswerOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridAnswerOutBuilder {
    answered: Option<bool>,
    asking: Option<bool>,
    by_person: Option<bool>,
    failed_because: Option<String>,
    question_id: Option<String>,
    source_count: Option<i64>,
    value: Option<serde_json::Value>,
    verdict: Option<GridAnswerOutVerdict>,
    wording_id: Option<String>,
}

impl GridAnswerOutBuilder {
    pub fn answered(mut self, value: bool) -> Self {
        self.answered = Some(value);
        self
    }

    pub fn asking(mut self, value: bool) -> Self {
        self.asking = Some(value);
        self
    }

    pub fn by_person(mut self, value: bool) -> Self {
        self.by_person = Some(value);
        self
    }

    pub fn failed_because(mut self, value: impl Into<String>) -> Self {
        self.failed_because = Some(value.into());
        self
    }

    pub fn question_id(mut self, value: impl Into<String>) -> Self {
        self.question_id = Some(value.into());
        self
    }

    pub fn source_count(mut self, value: i64) -> Self {
        self.source_count = Some(value);
        self
    }

    pub fn value(mut self, value: serde_json::Value) -> Self {
        self.value = Some(value);
        self
    }

    pub fn verdict(mut self, value: GridAnswerOutVerdict) -> Self {
        self.verdict = Some(value);
        self
    }

    pub fn wording_id(mut self, value: impl Into<String>) -> Self {
        self.wording_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GridAnswerOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`answered`](GridAnswerOutBuilder::answered)
    /// - [`asking`](GridAnswerOutBuilder::asking)
    /// - [`by_person`](GridAnswerOutBuilder::by_person)
    /// - [`question_id`](GridAnswerOutBuilder::question_id)
    /// - [`source_count`](GridAnswerOutBuilder::source_count)
    /// - [`value`](GridAnswerOutBuilder::value)
    pub fn build(self) -> Result<GridAnswerOut, BuildError> {
        Ok(GridAnswerOut {
            answered: self.answered.ok_or_else(|| BuildError::missing_field("answered"))?,
            asking: self.asking.ok_or_else(|| BuildError::missing_field("asking"))?,
            by_person: self.by_person.ok_or_else(|| BuildError::missing_field("by_person"))?,
            failed_because: self.failed_because,
            question_id: self.question_id.ok_or_else(|| BuildError::missing_field("question_id"))?,
            source_count: self.source_count.ok_or_else(|| BuildError::missing_field("source_count"))?,
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
            verdict: self.verdict,
            wording_id: self.wording_id,
        })
    }
}
