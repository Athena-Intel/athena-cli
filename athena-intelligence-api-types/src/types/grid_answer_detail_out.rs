pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GridAnswerDetailOut {
    /// Whether it was answered, even if nothing was found.
    #[serde(default)]
    pub answered: bool,
    /// When it did (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answered_at: Option<String>,
    /// Whether a run is asking it now.
    #[serde(default)]
    pub asking: bool,
    /// Whether a person wrote it. No run writes over it.
    #[serde(default)]
    pub by_person: bool,
    /// Why the last run left it empty, in a sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_because: Option<String>,
    pub found_value: serde_json::Value,
    /// The verdict found, also beneath a person's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found_verdict: Option<GridAnswerDetailOutFoundVerdict>,
    /// When they did (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person_at: Option<String>,
    /// What the person said of theirs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person_note: Option<String>,
    /// Who wrote their own answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person_user_id: Option<String>,
    /// The criterion or column it answers.
    #[serde(default)]
    pub question_id: String,
    /// Why it says so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// The run that wrote it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_id: Option<String>,
    /// How many pages say it.
    #[serde(default)]
    pub source_count: i64,
    /// The pages that say it.
    #[serde(default)]
    pub sources: Vec<GridSourceOut>,
    pub value: serde_json::Value,
    /// With a criterion: whether the row meets it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verdict: Option<GridAnswerDetailOutVerdict>,
    /// Names the wording asked now. An answer with another `wording_id` answered an earlier one. Null for a person's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wording_id: Option<String>,
}

impl GridAnswerDetailOut {
    pub fn builder() -> GridAnswerDetailOutBuilder {
        <GridAnswerDetailOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridAnswerDetailOutBuilder {
    answered: Option<bool>,
    answered_at: Option<String>,
    asking: Option<bool>,
    by_person: Option<bool>,
    failed_because: Option<String>,
    found_value: Option<serde_json::Value>,
    found_verdict: Option<GridAnswerDetailOutFoundVerdict>,
    person_at: Option<String>,
    person_note: Option<String>,
    person_user_id: Option<String>,
    question_id: Option<String>,
    reason: Option<String>,
    run_id: Option<String>,
    source_count: Option<i64>,
    sources: Option<Vec<GridSourceOut>>,
    value: Option<serde_json::Value>,
    verdict: Option<GridAnswerDetailOutVerdict>,
    wording_id: Option<String>,
}

impl GridAnswerDetailOutBuilder {
    pub fn answered(mut self, value: bool) -> Self {
        self.answered = Some(value);
        self
    }

    pub fn answered_at(mut self, value: impl Into<String>) -> Self {
        self.answered_at = Some(value.into());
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

    pub fn found_value(mut self, value: serde_json::Value) -> Self {
        self.found_value = Some(value);
        self
    }

    pub fn found_verdict(mut self, value: GridAnswerDetailOutFoundVerdict) -> Self {
        self.found_verdict = Some(value);
        self
    }

    pub fn person_at(mut self, value: impl Into<String>) -> Self {
        self.person_at = Some(value.into());
        self
    }

    pub fn person_note(mut self, value: impl Into<String>) -> Self {
        self.person_note = Some(value.into());
        self
    }

    pub fn person_user_id(mut self, value: impl Into<String>) -> Self {
        self.person_user_id = Some(value.into());
        self
    }

    pub fn question_id(mut self, value: impl Into<String>) -> Self {
        self.question_id = Some(value.into());
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn run_id(mut self, value: impl Into<String>) -> Self {
        self.run_id = Some(value.into());
        self
    }

    pub fn source_count(mut self, value: i64) -> Self {
        self.source_count = Some(value);
        self
    }

    pub fn sources(mut self, value: Vec<GridSourceOut>) -> Self {
        self.sources = Some(value);
        self
    }

    pub fn value(mut self, value: serde_json::Value) -> Self {
        self.value = Some(value);
        self
    }

    pub fn verdict(mut self, value: GridAnswerDetailOutVerdict) -> Self {
        self.verdict = Some(value);
        self
    }

    pub fn wording_id(mut self, value: impl Into<String>) -> Self {
        self.wording_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GridAnswerDetailOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`answered`](GridAnswerDetailOutBuilder::answered)
    /// - [`asking`](GridAnswerDetailOutBuilder::asking)
    /// - [`by_person`](GridAnswerDetailOutBuilder::by_person)
    /// - [`found_value`](GridAnswerDetailOutBuilder::found_value)
    /// - [`question_id`](GridAnswerDetailOutBuilder::question_id)
    /// - [`source_count`](GridAnswerDetailOutBuilder::source_count)
    /// - [`sources`](GridAnswerDetailOutBuilder::sources)
    /// - [`value`](GridAnswerDetailOutBuilder::value)
    pub fn build(self) -> Result<GridAnswerDetailOut, BuildError> {
        Ok(GridAnswerDetailOut {
            answered: self.answered.ok_or_else(|| BuildError::missing_field("answered"))?,
            answered_at: self.answered_at,
            asking: self.asking.ok_or_else(|| BuildError::missing_field("asking"))?,
            by_person: self.by_person.ok_or_else(|| BuildError::missing_field("by_person"))?,
            failed_because: self.failed_because,
            found_value: self.found_value.ok_or_else(|| BuildError::missing_field("found_value"))?,
            found_verdict: self.found_verdict,
            person_at: self.person_at,
            person_note: self.person_note,
            person_user_id: self.person_user_id,
            question_id: self.question_id.ok_or_else(|| BuildError::missing_field("question_id"))?,
            reason: self.reason,
            run_id: self.run_id,
            source_count: self.source_count.ok_or_else(|| BuildError::missing_field("source_count"))?,
            sources: self.sources.ok_or_else(|| BuildError::missing_field("sources"))?,
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
            verdict: self.verdict,
            wording_id: self.wording_id,
        })
    }
}
