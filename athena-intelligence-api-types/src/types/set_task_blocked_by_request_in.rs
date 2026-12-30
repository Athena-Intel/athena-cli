pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetTaskBlockedByRequestIn {
    /// The tasks that must be done before this one, each by its asset id or its number in the task's workspace (T-12). It replaces the list (an empty list clears it), but a task it waits on that the caller cannot open stays. Each must be a task of the same workspace the caller can open, never the task itself or one that already waits on it; at most 50.
    #[serde(default)]
    pub blocked_by: Vec<String>,
}

impl SetTaskBlockedByRequestIn {
    pub fn builder() -> SetTaskBlockedByRequestInBuilder {
        <SetTaskBlockedByRequestInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetTaskBlockedByRequestInBuilder {
    blocked_by: Option<Vec<String>>,
}

impl SetTaskBlockedByRequestInBuilder {
    pub fn blocked_by(mut self, value: Vec<String>) -> Self {
        self.blocked_by = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetTaskBlockedByRequestIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`blocked_by`](SetTaskBlockedByRequestInBuilder::blocked_by)
    pub fn build(self) -> Result<SetTaskBlockedByRequestIn, BuildError> {
        Ok(SetTaskBlockedByRequestIn {
            blocked_by: self.blocked_by.ok_or_else(|| BuildError::missing_field("blocked_by"))?,
        })
    }
}

