pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetNotebookMachineSizeIn {
    /// One of the sizes on offer, or null for the default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<NotebookMachineSizeOut>,
}

impl SetNotebookMachineSizeIn {
    pub fn builder() -> SetNotebookMachineSizeInBuilder {
        <SetNotebookMachineSizeInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetNotebookMachineSizeInBuilder {
    size: Option<NotebookMachineSizeOut>,
}

impl SetNotebookMachineSizeInBuilder {
    pub fn size(mut self, value: NotebookMachineSizeOut) -> Self {
        self.size = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetNotebookMachineSizeIn`].
    pub fn build(self) -> Result<SetNotebookMachineSizeIn, BuildError> {
        Ok(SetNotebookMachineSizeIn {
            size: self.size,
        })
    }
}

