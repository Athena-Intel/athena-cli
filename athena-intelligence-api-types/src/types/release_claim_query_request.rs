pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for release_claim
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReleaseClaimQueryRequest {
    /// Your own name for the worker that is calling (1 to 64 letters, digits, -, _ or .), for when several workers share one API key. A claim made with a name is that worker's: another worker of the same caller is refused the task while the claim is live, and only the same name renews it or gives it back. Left out, the call is the caller's own, as from the app. The name is yours to choose and grants nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worker: Option<String>,
}

impl ReleaseClaimQueryRequest {
    pub fn builder() -> ReleaseClaimQueryRequestBuilder {
        <ReleaseClaimQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReleaseClaimQueryRequestBuilder {
    worker: Option<String>,
}

impl ReleaseClaimQueryRequestBuilder {
    pub fn worker(mut self, value: impl Into<String>) -> Self {
        self.worker = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ReleaseClaimQueryRequest`].
    pub fn build(self) -> Result<ReleaseClaimQueryRequest, BuildError> {
        Ok(ReleaseClaimQueryRequest {
            worker: self.worker,
        })
    }
}

