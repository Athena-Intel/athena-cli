pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct StoppedGridRunOut {
    /// Whether it was going. False when it had ended already.
    #[serde(default)]
    pub stopping: bool,
}

impl StoppedGridRunOut {
    pub fn builder() -> StoppedGridRunOutBuilder {
        <StoppedGridRunOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct StoppedGridRunOutBuilder {
    stopping: Option<bool>,
}

impl StoppedGridRunOutBuilder {
    pub fn stopping(mut self, value: bool) -> Self {
        self.stopping = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`StoppedGridRunOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`stopping`](StoppedGridRunOutBuilder::stopping)
    pub fn build(self) -> Result<StoppedGridRunOut, BuildError> {
        Ok(StoppedGridRunOut {
            stopping: self.stopping.ok_or_else(|| BuildError::missing_field("stopping"))?,
        })
    }
}
