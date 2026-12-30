pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GridColumnIn {
    /// What is asked about each row, in your own words. Left out, the title is asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ask: Option<String>,
    /// What an answer is. `options`: one or more of the column's own `options`. `date`: a day, a month or a year, such as 2026-12-30, 2026-12 or 2026.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<GridColumnInFormat>,
    /// Whether the screen leaves it out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// The column to change. Left out, a new one is added.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// With the format `options`: what an answer may be.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<String>>,
    /// Where it stands: the lowest comes first. A new one goes last.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<f64>,
    /// The column's title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Its width on screen, in points.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<i64>,
}

impl GridColumnIn {
    pub fn builder() -> GridColumnInBuilder {
        <GridColumnInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridColumnInBuilder {
    ask: Option<String>,
    format: Option<GridColumnInFormat>,
    hidden: Option<bool>,
    id: Option<String>,
    options: Option<Vec<String>>,
    order: Option<f64>,
    title: Option<String>,
    width: Option<i64>,
}

impl GridColumnInBuilder {
    pub fn ask(mut self, value: impl Into<String>) -> Self {
        self.ask = Some(value.into());
        self
    }

    pub fn format(mut self, value: GridColumnInFormat) -> Self {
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

    pub fn order(mut self, value: f64) -> Self {
        self.order = Some(value);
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

    /// Consumes the builder and constructs a [`GridColumnIn`].
    pub fn build(self) -> Result<GridColumnIn, BuildError> {
        Ok(GridColumnIn {
            ask: self.ask,
            format: self.format,
            hidden: self.hidden,
            id: self.id,
            options: self.options,
            order: self.order,
            title: self.title,
            width: self.width,
        })
    }
}
