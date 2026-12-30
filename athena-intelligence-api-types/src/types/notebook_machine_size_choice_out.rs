pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct NotebookMachineSizeChoiceOut {
    /// Whether this person may pick one.
    #[serde(default)]
    pub can_change: bool,
    /// The size picked for the notebook. Null for the default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chosen: Option<NotebookMachineSizeOut>,
    /// The size a machine has when none is picked.
    #[serde(default)]
    pub default: NotebookMachineSizeOut,
    /// The sizes this person may pick now, the default first.
    #[serde(default)]
    pub sizes: Vec<NotebookMachineSizeOut>,
}

impl NotebookMachineSizeChoiceOut {
    pub fn builder() -> NotebookMachineSizeChoiceOutBuilder {
        <NotebookMachineSizeChoiceOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NotebookMachineSizeChoiceOutBuilder {
    can_change: Option<bool>,
    chosen: Option<NotebookMachineSizeOut>,
    default: Option<NotebookMachineSizeOut>,
    sizes: Option<Vec<NotebookMachineSizeOut>>,
}

impl NotebookMachineSizeChoiceOutBuilder {
    pub fn can_change(mut self, value: bool) -> Self {
        self.can_change = Some(value);
        self
    }

    pub fn chosen(mut self, value: NotebookMachineSizeOut) -> Self {
        self.chosen = Some(value);
        self
    }

    pub fn default(mut self, value: NotebookMachineSizeOut) -> Self {
        self.default = Some(value);
        self
    }

    pub fn sizes(mut self, value: Vec<NotebookMachineSizeOut>) -> Self {
        self.sizes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NotebookMachineSizeChoiceOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`can_change`](NotebookMachineSizeChoiceOutBuilder::can_change)
    /// - [`default`](NotebookMachineSizeChoiceOutBuilder::default)
    /// - [`sizes`](NotebookMachineSizeChoiceOutBuilder::sizes)
    pub fn build(self) -> Result<NotebookMachineSizeChoiceOut, BuildError> {
        Ok(NotebookMachineSizeChoiceOut {
            can_change: self.can_change.ok_or_else(|| BuildError::missing_field("can_change"))?,
            chosen: self.chosen,
            default: self.default.ok_or_else(|| BuildError::missing_field("default"))?,
            sizes: self.sizes.ok_or_else(|| BuildError::missing_field("sizes"))?,
        })
    }
}
