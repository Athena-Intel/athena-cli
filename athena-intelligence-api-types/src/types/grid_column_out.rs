pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct GridColumnOut {
    /// What is asked about each row, in your own words. Left out, the title is asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ask: Option<String>,
    /// What an answer is. `options`: one or more of the column's own `options`. `date`: a day, a month or a year, such as 2026-12-30, 2026-12 or 2026.
    pub format: GridColumnOutFormat,
    /// Whether the screen leaves it out.
    #[serde(default)]
    pub hidden: bool,
    /// The column's id.
    #[serde(default)]
    pub id: String,
    /// With the format `options`: what an answer may be.
    #[serde(default)]
    pub options: Vec<String>,
    /// The column's title.
    #[serde(default)]
    pub title: String,
    /// Its width on screen, in points.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
    /// Names the wording asked now. An answer with another `wording_id` answered an earlier one.
    #[serde(default)]
    pub wording_id: String,
}

impl GridColumnOut {
    pub fn builder() -> GridColumnOutBuilder {
        <GridColumnOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridColumnOutBuilder {
    ask: Option<String>,
    format: Option<GridColumnOutFormat>,
    hidden: Option<bool>,
    id: Option<String>,
    options: Option<Vec<String>>,
    title: Option<String>,
    width: Option<i64>,
    wording_id: Option<String>,
}

impl GridColumnOutBuilder {
    pub fn ask(mut self, value: impl Into<String>) -> Self {
        self.ask = Some(value.into());
        self
    }

    pub fn format(mut self, value: GridColumnOutFormat) -> Self {
        self.format = Some(value);
        self
    }

    pub fn hidden(mut self, value: bool) -> Self {
        self.hidden = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn options(mut self, value: Vec<String>) -> Self {
        self.options = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn width(mut self, value: i64) -> Self {
        self.width = Some(value);
        self
    }

    pub fn wording_id(mut self, value: impl Into<String>) -> Self {
        self.wording_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GridColumnOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`format`](GridColumnOutBuilder::format)
    /// - [`hidden`](GridColumnOutBuilder::hidden)
    /// - [`id`](GridColumnOutBuilder::id)
    /// - [`options`](GridColumnOutBuilder::options)
    /// - [`title`](GridColumnOutBuilder::title)
    /// - [`wording_id`](GridColumnOutBuilder::wording_id)
    pub fn build(self) -> Result<GridColumnOut, BuildError> {
        Ok(GridColumnOut {
            ask: self.ask,
            format: self.format.ok_or_else(|| BuildError::missing_field("format"))?,
            hidden: self.hidden.ok_or_else(|| BuildError::missing_field("hidden"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            options: self.options.ok_or_else(|| BuildError::missing_field("options"))?,
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
            width: self.width,
            wording_id: self.wording_id.ok_or_else(|| BuildError::missing_field("wording_id"))?,
        })
    }
}
