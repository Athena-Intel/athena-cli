pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for get
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct DashboardsGetQueryRequest {
    /// `draft`: the draft of a published dashboard; 404 with the code `no_draft` when there is none that you can see. `published`: what viewers see; 409 when the dashboard shows people each change as it is saved.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<GetDashboardsRequestState>,
}

impl DashboardsGetQueryRequest {
    pub fn builder() -> DashboardsGetQueryRequestBuilder {
        <DashboardsGetQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DashboardsGetQueryRequestBuilder {
    state: Option<GetDashboardsRequestState>,
}

impl DashboardsGetQueryRequestBuilder {
    pub fn state(mut self, value: GetDashboardsRequestState) -> Self {
        self.state = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DashboardsGetQueryRequest`].
    pub fn build(self) -> Result<DashboardsGetQueryRequest, BuildError> {
        Ok(DashboardsGetQueryRequest {
            state: self.state,
        })
    }
}

