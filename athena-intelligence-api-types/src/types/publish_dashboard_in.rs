pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PublishDashboardIn {
    /// You saw a dashboard that was never published: publish only while that is so. Not with `expected_version_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expect_unpublished: Option<bool>,
    /// The `published_version_id` you saw. When somebody published since, nothing is published (409, `publication_moved`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_version_id: Option<String>,
    /// The `published_version_number` you saw, with `expected_version_id`: it also tells apart two publications of the same version.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_version_number: Option<i64>,
    /// A note kept with the publication in its history.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// An earlier version this dashboard published, to publish again instead of the draft. It gets the next number, and the draft stays as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
}

impl PublishDashboardIn {
    pub fn builder() -> PublishDashboardInBuilder {
        <PublishDashboardInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PublishDashboardInBuilder {
    expect_unpublished: Option<bool>,
    expected_version_id: Option<String>,
    expected_version_number: Option<i64>,
    note: Option<String>,
    version_id: Option<String>,
}

impl PublishDashboardInBuilder {
    pub fn expect_unpublished(mut self, value: bool) -> Self {
        self.expect_unpublished = Some(value);
        self
    }

    pub fn expected_version_id(mut self, value: impl Into<String>) -> Self {
        self.expected_version_id = Some(value.into());
        self
    }

    pub fn expected_version_number(mut self, value: i64) -> Self {
        self.expected_version_number = Some(value);
        self
    }

    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    pub fn version_id(mut self, value: impl Into<String>) -> Self {
        self.version_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PublishDashboardIn`].
    pub fn build(self) -> Result<PublishDashboardIn, BuildError> {
        Ok(PublishDashboardIn {
            expect_unpublished: self.expect_unpublished,
            expected_version_id: self.expected_version_id,
            expected_version_number: self.expected_version_number,
            note: self.note,
            version_id: self.version_id,
        })
    }
}

