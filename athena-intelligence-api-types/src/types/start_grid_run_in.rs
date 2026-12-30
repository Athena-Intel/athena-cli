pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StartGridRunIn {
    /// How hard to look: `quick`, `standard` or `thorough`. Deeper finds more and is surer, takes longer and costs more.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<StartGridRunInDepth>,
    /// `find`: look for new rows, check them against the criteria and answer the columns of those that may meet them. `fill`: answer for rows the Grid has.
    pub kind: StartGridRunInKind,
    /// The `most_usd` you were quoted and agreed to. When it would cost more now, nothing is started (409, `costs_more`).
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub most_usd: f64,
    /// With `fill`: leave alone what has an answer to the question as it is worded now. A person's own answer is never asked again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub only_missing: Option<bool>,
    /// With `fill`: the criteria and columns to answer. All of them when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question_ids: Option<Vec<String>>,
    /// An id of your own for this start, such as a UUID. Sent again, it answers the run it started and starts no other.
    #[serde(default)]
    pub request_id: String,
    /// With `fill`: the rows. Every row when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub row_ids: Option<Vec<String>>,
    /// With `find`: how many rows that meet every criterion to look for. 25 when left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<i64>,
}

impl StartGridRunIn {
    pub fn builder() -> StartGridRunInBuilder {
        <StartGridRunInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StartGridRunInBuilder {
    depth: Option<StartGridRunInDepth>,
    kind: Option<StartGridRunInKind>,
    most_usd: Option<f64>,
    only_missing: Option<bool>,
    question_ids: Option<Vec<String>>,
    request_id: Option<String>,
    row_ids: Option<Vec<String>>,
    target: Option<i64>,
}

impl StartGridRunInBuilder {
    pub fn depth(mut self, value: StartGridRunInDepth) -> Self {
        self.depth = Some(value);
        self
    }

    pub fn kind(mut self, value: StartGridRunInKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn most_usd(mut self, value: f64) -> Self {
        self.most_usd = Some(value);
        self
    }

    pub fn only_missing(mut self, value: bool) -> Self {
        self.only_missing = Some(value);
        self
    }

    pub fn question_ids(mut self, value: Vec<String>) -> Self {
        self.question_ids = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    pub fn row_ids(mut self, value: Vec<String>) -> Self {
        self.row_ids = Some(value);
        self
    }

    pub fn target(mut self, value: i64) -> Self {
        self.target = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StartGridRunIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](StartGridRunInBuilder::kind)
    /// - [`most_usd`](StartGridRunInBuilder::most_usd)
    /// - [`request_id`](StartGridRunInBuilder::request_id)
    pub fn build(self) -> Result<StartGridRunIn, BuildError> {
        Ok(StartGridRunIn {
            depth: self.depth,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            most_usd: self.most_usd.ok_or_else(|| BuildError::missing_field("most_usd"))?,
            only_missing: self.only_missing,
            question_ids: self.question_ids,
            request_id: self.request_id.ok_or_else(|| BuildError::missing_field("request_id"))?,
            row_ids: self.row_ids,
            target: self.target,
        })
    }
}

