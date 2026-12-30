pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// What the caller has set in one app.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AppPreferencesResponseOut {
    /// The app's asset id.
    #[serde(default)]
    pub asset_id: String,
    /// Every key the caller has set in this app, with its value and when they set it. Empty when they have set none.
    #[serde(default)]
    pub preferences: HashMap<String, AppPreferenceOut>,
}

impl AppPreferencesResponseOut {
    pub fn builder() -> AppPreferencesResponseOutBuilder {
        <AppPreferencesResponseOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AppPreferencesResponseOutBuilder {
    asset_id: Option<String>,
    preferences: Option<HashMap<String, AppPreferenceOut>>,
}

impl AppPreferencesResponseOutBuilder {
    pub fn asset_id(mut self, value: impl Into<String>) -> Self {
        self.asset_id = Some(value.into());
        self
    }

    pub fn preferences(mut self, value: HashMap<String, AppPreferenceOut>) -> Self {
        self.preferences = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AppPreferencesResponseOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset_id`](AppPreferencesResponseOutBuilder::asset_id)
    /// - [`preferences`](AppPreferencesResponseOutBuilder::preferences)
    pub fn build(self) -> Result<AppPreferencesResponseOut, BuildError> {
        Ok(AppPreferencesResponseOut {
            asset_id: self.asset_id.ok_or_else(|| BuildError::missing_field("asset_id"))?,
            preferences: self.preferences.ok_or_else(|| BuildError::missing_field("preferences"))?,
        })
    }
}
