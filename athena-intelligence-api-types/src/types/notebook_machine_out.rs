pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct NotebookMachineOut {
    /// The machine is on, and an application may use its kernel.
    #[serde(default)]
    pub can_join: bool,
    /// When the machine is on and `can_join` is false: why, in a sentence for the person. The usual one is that the notebook was started in Athena; stopping it and starting it here is the way in, and ends it for everyone who has it open.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cannot_join_reason: Option<String>,
    /// What the notebook's kernel is doing, in Jupyter's word (`idle`, `busy`, `starting`, `restarting`, ...). Null when the machine is not on, no kernel runs yet, or `can_join` is false.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kernel_status: Option<String>,
    /// A sentence for the person. While the machine is off: why, as far as Athena knows; null when a person stopped it, or it never ran. While it is on: that it has been on for longer than its sign-in lasts, else null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<String>,
    /// The size the machine has now. Null when it is not on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<NotebookMachineSizeOut>,
    /// A sentence for the person when the machine did not get the size picked for the notebook, else null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_notice: Option<String>,
    /// `off`: nothing runs, and starting it is all it needs. `failed`: stop it, then start it again.
    pub status: NotebookMachineOutStatus,
}

impl NotebookMachineOut {
    pub fn builder() -> NotebookMachineOutBuilder {
        <NotebookMachineOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NotebookMachineOutBuilder {
    can_join: Option<bool>,
    cannot_join_reason: Option<String>,
    kernel_status: Option<String>,
    notice: Option<String>,
    size: Option<NotebookMachineSizeOut>,
    size_notice: Option<String>,
    status: Option<NotebookMachineOutStatus>,
}

impl NotebookMachineOutBuilder {
    pub fn can_join(mut self, value: bool) -> Self {
        self.can_join = Some(value);
        self
    }

    pub fn cannot_join_reason(mut self, value: impl Into<String>) -> Self {
        self.cannot_join_reason = Some(value.into());
        self
    }

    pub fn kernel_status(mut self, value: impl Into<String>) -> Self {
        self.kernel_status = Some(value.into());
        self
    }

    pub fn notice(mut self, value: impl Into<String>) -> Self {
        self.notice = Some(value.into());
        self
    }

    pub fn size(mut self, value: NotebookMachineSizeOut) -> Self {
        self.size = Some(value);
        self
    }

    pub fn size_notice(mut self, value: impl Into<String>) -> Self {
        self.size_notice = Some(value.into());
        self
    }

    pub fn status(mut self, value: NotebookMachineOutStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NotebookMachineOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`can_join`](NotebookMachineOutBuilder::can_join)
    /// - [`status`](NotebookMachineOutBuilder::status)
    pub fn build(self) -> Result<NotebookMachineOut, BuildError> {
        Ok(NotebookMachineOut {
            can_join: self.can_join.ok_or_else(|| BuildError::missing_field("can_join"))?,
            cannot_join_reason: self.cannot_join_reason,
            kernel_status: self.kernel_status,
            notice: self.notice,
            size: self.size,
            size_notice: self.size_notice,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
