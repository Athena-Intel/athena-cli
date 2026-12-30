pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SaveDashboardVersionIn {
    /// What to call it. Left out, it is named by its date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl SaveDashboardVersionIn {
    pub fn builder() -> SaveDashboardVersionInBuilder {
        <SaveDashboardVersionInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SaveDashboardVersionInBuilder {
    name: Option<String>,
}

impl SaveDashboardVersionInBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SaveDashboardVersionIn`].
    pub fn build(self) -> Result<SaveDashboardVersionIn, BuildError> {
        Ok(SaveDashboardVersionIn {
            name: self.name,
        })
    }
}

