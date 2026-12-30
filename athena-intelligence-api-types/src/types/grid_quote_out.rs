pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GridQuoteOut {
    /// What it would cost, about.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub about_usd: f64,
    /// The answers it would look for.
    #[serde(default)]
    pub answers: i64,
    /// What it would cost at most.
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub most_usd: f64,
    /// The rows it would find or answer for.
    #[serde(default)]
    pub rows: i64,
}

impl GridQuoteOut {
    pub fn builder() -> GridQuoteOutBuilder {
        <GridQuoteOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridQuoteOutBuilder {
    about_usd: Option<f64>,
    answers: Option<i64>,
    most_usd: Option<f64>,
    rows: Option<i64>,
}

impl GridQuoteOutBuilder {
    pub fn about_usd(mut self, value: f64) -> Self {
        self.about_usd = Some(value);
        self
    }

    pub fn answers(mut self, value: i64) -> Self {
        self.answers = Some(value);
        self
    }

    pub fn most_usd(mut self, value: f64) -> Self {
        self.most_usd = Some(value);
        self
    }

    pub fn rows(mut self, value: i64) -> Self {
        self.rows = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GridQuoteOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`about_usd`](GridQuoteOutBuilder::about_usd)
    /// - [`answers`](GridQuoteOutBuilder::answers)
    /// - [`most_usd`](GridQuoteOutBuilder::most_usd)
    /// - [`rows`](GridQuoteOutBuilder::rows)
    pub fn build(self) -> Result<GridQuoteOut, BuildError> {
        Ok(GridQuoteOut {
            about_usd: self.about_usd.ok_or_else(|| BuildError::missing_field("about_usd"))?,
            answers: self.answers.ok_or_else(|| BuildError::missing_field("answers"))?,
            most_usd: self.most_usd.ok_or_else(|| BuildError::missing_field("most_usd"))?,
            rows: self.rows.ok_or_else(|| BuildError::missing_field("rows"))?,
        })
    }
}
