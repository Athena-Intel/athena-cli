pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GridSourceOut {
    /// The page's title, where it is known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The page's address.
    #[serde(default)]
    pub url: String,
}

impl GridSourceOut {
    pub fn builder() -> GridSourceOutBuilder {
        <GridSourceOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GridSourceOutBuilder {
    title: Option<String>,
    url: Option<String>,
}

impl GridSourceOutBuilder {
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GridSourceOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`url`](GridSourceOutBuilder::url)
    pub fn build(self) -> Result<GridSourceOut, BuildError> {
        Ok(GridSourceOut {
            title: self.title,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
