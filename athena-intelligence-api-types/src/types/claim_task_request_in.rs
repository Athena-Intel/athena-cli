pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Claim a task, or renew a claim the caller already holds.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ClaimTaskRequestIn {
    /// How long the claim holds, in minutes (30 when left out).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lease_minutes: Option<i64>,
    /// Your own name for the worker that is calling (1 to 64 letters, digits, -, _ or .), for when several workers share one API key. A claim made with a name is that worker's: another worker of the same caller is refused the task while the claim is live, and only the same name renews it or gives it back. Left out, the call is the caller's own, as from the app. The name is yours to choose and grants nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worker: Option<String>,
}

impl ClaimTaskRequestIn {
    pub fn builder() -> ClaimTaskRequestInBuilder {
        <ClaimTaskRequestInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ClaimTaskRequestInBuilder {
    lease_minutes: Option<i64>,
    worker: Option<String>,
}

impl ClaimTaskRequestInBuilder {
    pub fn lease_minutes(mut self, value: i64) -> Self {
        self.lease_minutes = Some(value);
        self
    }

    pub fn worker(mut self, value: impl Into<String>) -> Self {
        self.worker = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ClaimTaskRequestIn`].
    pub fn build(self) -> Result<ClaimTaskRequestIn, BuildError> {
        Ok(ClaimTaskRequestIn {
            lease_minutes: self.lease_minutes,
            worker: self.worker,
        })
    }
}
