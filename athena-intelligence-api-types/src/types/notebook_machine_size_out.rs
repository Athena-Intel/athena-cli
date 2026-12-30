pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct NotebookMachineSizeOut {
    /// Memory it has, in GiB.
    #[serde(default)]
    pub memory_gib: i64,
    /// vCPUs the machine has.
    #[serde(default)]
    pub vcpus: i64,
}

impl NotebookMachineSizeOut {
    pub fn builder() -> NotebookMachineSizeOutBuilder {
        <NotebookMachineSizeOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NotebookMachineSizeOutBuilder {
    memory_gib: Option<i64>,
    vcpus: Option<i64>,
}

impl NotebookMachineSizeOutBuilder {
    pub fn memory_gib(mut self, value: i64) -> Self {
        self.memory_gib = Some(value);
        self
    }

    pub fn vcpus(mut self, value: i64) -> Self {
        self.vcpus = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NotebookMachineSizeOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`memory_gib`](NotebookMachineSizeOutBuilder::memory_gib)
    /// - [`vcpus`](NotebookMachineSizeOutBuilder::vcpus)
    pub fn build(self) -> Result<NotebookMachineSizeOut, BuildError> {
        Ok(NotebookMachineSizeOut {
            memory_gib: self.memory_gib.ok_or_else(|| BuildError::missing_field("memory_gib"))?,
            vcpus: self.vcpus.ok_or_else(|| BuildError::missing_field("vcpus"))?,
        })
    }
}
