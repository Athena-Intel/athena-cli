use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct NotebooksClient {
    pub http_client: HttpClient,
}

impl NotebooksClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Stop what the notebook's kernel is running now, whoever started it. Variables stay. With no kernel running it changes nothing.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn interrupt_kernel(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<NotebookMachineOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/notebooks/{}/kernel/interrupt", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Restart the notebook's kernel, which everyone who runs the notebook shares: what is running ends and every variable is gone. The machine, the cells and their outputs stay.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn restart_kernel(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<NotebookMachineOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/notebooks/{}/kernel/restart", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// A ticket for one live connection to the notebook's kernel, the way to run cells. Open the WebSocket `/api/v0/notebooks/{asset_id}/kernel/socket` on this API's host within a minute, from the same page, offering the subprotocols `v1.kernel.websocket.jupyter.org`, `bearer` and the ticket, in that order. It then carries Jupyter's kernel messages both ways. `?session_id=` names the connection: one opened again under the same name is sent what the kernel said while nobody was connected. The connection is closed with 4403 when the person may no longer run the notebook, 4409 when the machine stops, and 1013 when to try again: ask for a new ticket each time. The machine must be on; this never starts it.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create_kernel_ticket(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<NotebookKernelTicketOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/notebooks/{}/kernel/ticket", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Whether the machine a notebook runs on is on, its size, and what its kernel is doing. A notebook has one machine and one kernel, shared by everyone who runs it, in Athena or in an application. Reading this never starts the machine and never keeps it awake: it stops by itself after 30 minutes without use.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_machine(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<NotebookMachineOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/notebooks/{}/machine", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// The size the notebook's machine starts at, and the sizes this person may pick. The size a running machine has is in the machine's own answer, and can differ until it next starts.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_machine_size(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<NotebookMachineSizeChoiceOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/notebooks/{}/machine/size", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Pick the size the notebook's machine starts at, for everyone who runs it, or null for the default. A running machine keeps its size until it next starts. The person must be a member of the notebook's workspace. When the size can't be given at the start, the notebook starts at the default and `size_notice` says so.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn set_machine_size(
        &self,
        asset_id: &str,
        request: &SetNotebookMachineSizeIn,
        options: Option<RequestOptions>,
    ) -> Result<NotebookMachineSizeChoiceOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("api/v0/notebooks/{}/machine/size", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Start the machine a notebook runs on, at the size picked for it, or join the one already running. Answers once the kernel is there, which takes a few seconds, and up to a few minutes when no machine is ready. A machine started in Athena is left as it is and can't be joined: the answer then has `can_join` false and says why. A machine started here signs in to Athena with a key of its own that lasts eight hours and reaches this workspace alone, whoever runs code on it.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn start_machine(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<NotebookMachineOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/notebooks/{}/machine/start", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Stop the machine a notebook runs on, wherever it was started. It ends for everyone who has the notebook open, and what its variables held is gone; its cells and outputs stay. Ask the person first when somebody else may be using it. Stopping one that is off changes nothing.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn stop_machine(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<NotebookMachineOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/notebooks/{}/machine/stop", asset_id),
                None,
                None,
                options,
            )
            .await
    }
}
