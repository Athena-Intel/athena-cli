pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct HoldTaskRequestIn {
    /// What sort of wait it is, in one short lowercase word: needs_input (when left out), awaiting_approval, failed (the worker gave up; what waits on the task keeps waiting), or a word of your own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// What the task waits for, in one line (at most 500 characters): the question, or what is needed. Everyone who can open the task reads it.
    #[serde(default)]
    pub reason: String,
    /// Your own name for the worker that is calling (1 to 64 letters, digits, -, _ or .), for when several workers share one API key. A claim made with a name is that worker's: another worker of the same caller is refused the task while the claim is live, and only the same name renews it or gives it back. Left out, the call is the caller's own, as from the app. The name is yours to choose and grants nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worker: Option<String>,
}

impl HoldTaskRequestIn {
    pub fn builder() -> HoldTaskRequestInBuilder {
        <HoldTaskRequestInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HoldTaskRequestInBuilder {
    kind: Option<String>,
    reason: Option<String>,
    worker: Option<String>,
}

impl HoldTaskRequestInBuilder {
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn worker(mut self, value: impl Into<String>) -> Self {
        self.worker = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`HoldTaskRequestIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](HoldTaskRequestInBuilder::reason)
    pub fn build(self) -> Result<HoldTaskRequestIn, BuildError> {
        Ok(HoldTaskRequestIn {
            kind: self.kind,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            worker: self.worker,
        })
    }
}

