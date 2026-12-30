pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct DashboardVersionOut {
    /// An agent or an automatic step did it for that person.
    #[serde(default)]
    pub automated: bool,
    /// `saved`: somebody saved or published it, or it was kept before a restore or a discard. `autosave`: kept by itself. `restore`: not a version but the moment one was restored (`restored_version_id`).
    pub kind: DashboardVersionOutKind,
    /// Its name, or a dated one.
    #[serde(default)]
    pub name: String,
    /// Whether it is the version viewers see.
    #[serde(default)]
    pub published: bool,
    /// With `restore`: the version that was brought back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restored_version_id: Option<String>,
    /// When (ISO 8601).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saved_at: Option<String>,
    /// Who, by name.
    #[serde(default)]
    pub saved_by: String,
    /// The version's id. Null for a `restore`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
}

impl DashboardVersionOut {
    pub fn builder() -> DashboardVersionOutBuilder {
        <DashboardVersionOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DashboardVersionOutBuilder {
    automated: Option<bool>,
    kind: Option<DashboardVersionOutKind>,
    name: Option<String>,
    published: Option<bool>,
    restored_version_id: Option<String>,
    saved_at: Option<String>,
    saved_by: Option<String>,
    version_id: Option<String>,
}

impl DashboardVersionOutBuilder {
    pub fn automated(mut self, value: bool) -> Self {
        self.automated = Some(value);
        self
    }

    pub fn kind(mut self, value: DashboardVersionOutKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn published(mut self, value: bool) -> Self {
        self.published = Some(value);
        self
    }

    pub fn restored_version_id(mut self, value: impl Into<String>) -> Self {
        self.restored_version_id = Some(value.into());
        self
    }

    pub fn saved_at(mut self, value: impl Into<String>) -> Self {
        self.saved_at = Some(value.into());
        self
    }

    pub fn saved_by(mut self, value: impl Into<String>) -> Self {
        self.saved_by = Some(value.into());
        self
    }

    pub fn version_id(mut self, value: impl Into<String>) -> Self {
        self.version_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`DashboardVersionOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`automated`](DashboardVersionOutBuilder::automated)
    /// - [`kind`](DashboardVersionOutBuilder::kind)
    /// - [`name`](DashboardVersionOutBuilder::name)
    /// - [`published`](DashboardVersionOutBuilder::published)
    /// - [`saved_by`](DashboardVersionOutBuilder::saved_by)
    pub fn build(self) -> Result<DashboardVersionOut, BuildError> {
        Ok(DashboardVersionOut {
            automated: self.automated.ok_or_else(|| BuildError::missing_field("automated"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            published: self.published.ok_or_else(|| BuildError::missing_field("published"))?,
            restored_version_id: self.restored_version_id,
            saved_at: self.saved_at,
            saved_by: self.saved_by.ok_or_else(|| BuildError::missing_field("saved_by"))?,
            version_id: self.version_id,
        })
    }
}
