pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct NotebookKernelTicketOut {
    /// How long the ticket can still be used.
    #[serde(default)]
    pub expires_in_seconds: i64,
    /// Opens one connection to the kernel, once.
    #[serde(default)]
    pub ticket: String,
}

impl NotebookKernelTicketOut {
    pub fn builder() -> NotebookKernelTicketOutBuilder {
        <NotebookKernelTicketOutBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NotebookKernelTicketOutBuilder {
    expires_in_seconds: Option<i64>,
    ticket: Option<String>,
}

impl NotebookKernelTicketOutBuilder {
    pub fn expires_in_seconds(mut self, value: i64) -> Self {
        self.expires_in_seconds = Some(value);
        self
    }

    pub fn ticket(mut self, value: impl Into<String>) -> Self {
        self.ticket = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`NotebookKernelTicketOut`].
    /// This method will fail if any of the following fields are not set:
    /// - [`expires_in_seconds`](NotebookKernelTicketOutBuilder::expires_in_seconds)
    /// - [`ticket`](NotebookKernelTicketOutBuilder::ticket)
    pub fn build(self) -> Result<NotebookKernelTicketOut, BuildError> {
        Ok(NotebookKernelTicketOut {
            expires_in_seconds: self.expires_in_seconds.ok_or_else(|| BuildError::missing_field("expires_in_seconds"))?,
            ticket: self.ticket.ok_or_else(|| BuildError::missing_field("ticket"))?,
        })
    }
}
