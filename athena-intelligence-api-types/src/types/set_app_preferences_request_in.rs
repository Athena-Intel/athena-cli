pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SetAppPreferencesRequestIn {
    /// The keys to remove. A key the person never set is not an error. A key cannot be both set and removed in one request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remove: Option<Vec<String>>,
    /// The keys to set, each with its value and, optionally, when the person made the change. A key is 1 to 64 characters: a lowercase letter or digit first, then lowercase letters, digits, dots, underscores or hyphens. At most 32 keys in one request, set and removed together, and 64 per person in one app after it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set: Option<HashMap<String, AppPreferenceIn>>,
}

impl SetAppPreferencesRequestIn {
    pub fn builder() -> SetAppPreferencesRequestInBuilder {
        <SetAppPreferencesRequestInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetAppPreferencesRequestInBuilder {
    remove: Option<Vec<String>>,
    set: Option<HashMap<String, AppPreferenceIn>>,
}

impl SetAppPreferencesRequestInBuilder {
    pub fn remove(mut self, value: Vec<String>) -> Self {
        self.remove = Some(value);
        self
    }

    pub fn set(mut self, value: HashMap<String, AppPreferenceIn>) -> Self {
        self.set = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetAppPreferencesRequestIn`].
    pub fn build(self) -> Result<SetAppPreferencesRequestIn, BuildError> {
        Ok(SetAppPreferencesRequestIn {
            remove: self.remove,
            set: self.set,
        })
    }
}

