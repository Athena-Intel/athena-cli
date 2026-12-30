use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct GridsClient {
    pub http_client: HttpClient,
}

impl GridsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Read what a Grid looks for, the criteria it checks each row against, its columns, how many rows it holds and its latest runs. Its rows are read with `query_rows`.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get(
        &self,
        asset_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<GridOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/grids/{}", asset_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Change what a Grid looks for, its criteria and its columns. What you leave out stays as it is, so two people can change two columns at once. Nothing is asked of the web: start a run for that. Answers to an earlier wording stay, each with the `wording_id` it answered. Needs edit access.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn update(
        &self,
        asset_id: &str,
        request: &UpdateGridIn,
        options: Option<RequestOptions>,
    ) -> Result<GridOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("api/v0/grids/{}", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Read what changed in a Grid's rows, answers and runs after a change you have seen, to keep a page current while a run works. What the Grid asks is not in it.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `since` - The `change` you last read.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_changes(
        &self,
        asset_id: &str,
        request: &ListChangesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GridChangesOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/grids/{}/changes", asset_id),
                None,
                QueryBuilder::new()
                    .int("since", request.since.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Read a page of a Grid's rows with their answers: all of them, or those that match, fit filters or hold some words, in the order you ask for. Why an answer says what it says, and its sources, come with `get_row`.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn query_rows(
        &self,
        asset_id: &str,
        request: &QueryGridRowsIn,
        options: Option<RequestOptions>,
    ) -> Result<GridRowsOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/grids/{}/rows/query", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Take rows out of a Grid. They are kept: no run finds them again, and `restore_rows` puts them back where they were. Needs edit access.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn remove_rows(
        &self,
        asset_id: &str,
        request: &GridRowIdsIn,
        options: Option<RequestOptions>,
    ) -> Result<GridRowsChangedOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/grids/{}/rows/remove", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Put back rows a person took out of a Grid, where they were and with their answers. Needs edit access.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn restore_rows(
        &self,
        asset_id: &str,
        request: &GridRowIdsIn,
        options: Option<RequestOptions>,
    ) -> Result<GridRowsChangedOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/grids/{}/rows/restore", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Read one row whole: what the search service knows of it, and each answer with why it says so, the pages it is from, and what was found beneath a person's own.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `row_id` - A row's id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_row(
        &self,
        asset_id: &str,
        row_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<GridRowDetailOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/grids/{}/rows/{}", asset_id, row_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Write your own answer in a cell, or your own verdict on a criterion. It shows from now on and no run writes over it. What was found stays beneath it. Needs edit access.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `row_id` - A row's id.
    /// * `question_id` - A criterion's or a column's id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn set_answer(
        &self,
        asset_id: &str,
        row_id: &str,
        question_id: &str,
        request: &SetGridAnswerIn,
        options: Option<RequestOptions>,
    ) -> Result<GridChangedOut, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!(
                    "api/v0/grids/{}/rows/{}/answers/{}",
                    asset_id, row_id, question_id
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Take a person's own answer off a cell, so what was found shows again. What was found is never deleted. Needs edit access.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `row_id` - A row's id.
    /// * `question_id` - A criterion's or a column's id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn clear_answer(
        &self,
        asset_id: &str,
        row_id: &str,
        question_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<GridChangedOut, ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!(
                    "api/v0/grids/{}/rows/{}/answers/{}",
                    asset_id, row_id, question_id
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// List what a cell said before, newest first: each answer a run or a person replaced, with who or what wrote it.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `row_id` - A row's id.
    /// * `question_id` - A criterion's or a column's id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_answer_history(
        &self,
        asset_id: &str,
        row_id: &str,
        question_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<GridAnswerHistoryOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v0/grids/{}/rows/{}/answers/{}/history",
                    asset_id, row_id, question_id
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// List the runs of a Grid, newest first, with what each one cost.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `limit` - The most to list.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_runs(
        &self,
        asset_id: &str,
        request: &GridsListRunsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GridRunsOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/grids/{}/runs", asset_id),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Start a run: look for new rows on the web, or answer for rows the Grid has. It spends money, never more than the `most_usd` you send. It works on its own: rows and answers appear in the Grid as they come (`list_changes`). Needs edit access and a membership of the Grid's workspace.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn start_run(
        &self,
        asset_id: &str,
        request: &StartGridRunIn,
        options: Option<RequestOptions>,
    ) -> Result<GridRunOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/grids/{}/runs", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Ask what a run would do and cost, about and at most. Nothing is asked of the web and nothing is spent.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn quote_run(
        &self,
        asset_id: &str,
        request: &GridRunIn,
        options: Option<RequestOptions>,
    ) -> Result<GridQuoteOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/grids/{}/runs/quote", asset_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Read how a run is going, or how it ended and what it cost.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `run_id` - A run's id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_run(
        &self,
        asset_id: &str,
        run_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<GridRunOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("api/v0/grids/{}/runs/{}", asset_id, run_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Stop a run. It ends within a few seconds, and what it found stays. What it has asked by then is paid for. Needs edit access.
    ///
    /// # Arguments
    ///
    /// * `asset_id` - The Grid's asset id.
    /// * `run_id` - A run's id.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn stop_run(
        &self,
        asset_id: &str,
        run_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<StoppedGridRunOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("api/v0/grids/{}/runs/{}/stop", asset_id, run_id),
                None,
                None,
                options,
            )
            .await
    }
}
