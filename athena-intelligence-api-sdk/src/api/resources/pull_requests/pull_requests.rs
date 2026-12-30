use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct PullRequestsClient {
    pub http_client: HttpClient,
}

impl PullRequestsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// One page of the repositories the signed-in person connected in a workspace with their own GitHub account, by name and then by id, each with whether they turned on **Pull requests in apps** for it. A repository on the workspace's shared connection is not listed: nothing there acts as them. When one is renamed, connected or disconnected between two pages, the page token is refused (invalid_page_token) rather than a row skipped: start again from the first page. The person must be signed in to Athena: an API key is refused.
    ///
    /// # Arguments
    ///
    /// * `workspace_id` - The workspace of the repositories.
    /// * `limit` - How many repositories.
    /// * `page_token` - The next_page_token of the page before, for the next one.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_repositories(
        &self,
        request: &ListRepositoriesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PullRequestRepositoriesOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "api/v0/connectors/github-repositories",
                None,
                QueryBuilder::new()
                    .string("workspace_id", request.workspace_id.clone())
                    .int("limit", request.limit.clone())
                    .serialize("page_token", request.page_token.clone())
                    .build(),
                options,
            )
            .await
    }

    /// A pull request itself: its description, state, branches, size, labels, requested reviewers and submitted reviews, at most 100 of each of the last three. Its commits, files, checks, comments and review threads are lists of their own. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.
    ///
    /// # Arguments
    ///
    /// * `catalog_asset_id` - The GitHub catalog of the repository.
    /// * `number` - The pull request's number.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get(
        &self,
        catalog_asset_id: &str,
        number: i64,
        options: Option<RequestOptions>,
    ) -> Result<PullRequestDetailsOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v0/connectors/{}/pull-requests/{}",
                    catalog_asset_id, number
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// One page of the checks on a pull request's newest commit, by name: check runs, and the commit statuses older integrations post, in one shape. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.
    ///
    /// # Arguments
    ///
    /// * `catalog_asset_id` - The GitHub catalog of the repository.
    /// * `number` - The pull request's number.
    /// * `limit` - How many checks.
    /// * `page_token` - The next_page_token of the page before, for the next one.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_checks(
        &self,
        catalog_asset_id: &str,
        number: i64,
        request: &ListChecksQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PullRequestChecksOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v0/connectors/{}/pull-requests/{}/checks",
                    catalog_asset_id, number
                ),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .serialize("page_token", request.page_token.clone())
                    .build(),
                options,
            )
            .await
    }

    /// One page of the comments in a pull request's conversation, oldest first. Comments on the code are in its review threads. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.
    ///
    /// # Arguments
    ///
    /// * `catalog_asset_id` - The GitHub catalog of the repository.
    /// * `number` - The pull request's number.
    /// * `limit` - How many comments.
    /// * `page_token` - The next_page_token of the page before, for the next one.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_comments(
        &self,
        catalog_asset_id: &str,
        number: i64,
        request: &ListCommentsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PullRequestCommentsOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v0/connectors/{}/pull-requests/{}/comments",
                    catalog_asset_id, number
                ),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .serialize("page_token", request.page_token.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Add a comment to a pull request's conversation, on GitHub, as the person. Sent once: after github_unconfirmed, read the comments before sending it again. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.
    ///
    /// # Arguments
    ///
    /// * `catalog_asset_id` - The GitHub catalog of the repository.
    /// * `number` - The pull request's number.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn add_comment(
        &self,
        catalog_asset_id: &str,
        number: i64,
        request: &PullRequestCommentIn,
        options: Option<RequestOptions>,
    ) -> Result<PullRequestCommentOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v0/connectors/{}/pull-requests/{}/comments",
                    catalog_asset_id, number
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// One page of a pull request's commits, oldest first, each with what its checks come to. GitHub lists at most 250 of them. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.
    ///
    /// # Arguments
    ///
    /// * `catalog_asset_id` - The GitHub catalog of the repository.
    /// * `number` - The pull request's number.
    /// * `limit` - How many commits.
    /// * `page_token` - The next_page_token of the page before, for the next one.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_commits(
        &self,
        catalog_asset_id: &str,
        number: i64,
        request: &ListCommitsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PullRequestCommitsOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v0/connectors/{}/pull-requests/{}/commits",
                    catalog_asset_id, number
                ),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .serialize("page_token", request.page_token.clone())
                    .build(),
                options,
            )
            .await
    }

    /// One page of the files a pull request changes, each with its change as a unified diff. GitHub lists at most 3,000 files. A patch is cut at 100,000 characters, and a page holds 1,000,000 of them in all. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.
    ///
    /// # Arguments
    ///
    /// * `catalog_asset_id` - The GitHub catalog of the repository.
    /// * `number` - The pull request's number.
    /// * `limit` - How many files.
    /// * `page_token` - The next_page_token of the page before, for the next one.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_files(
        &self,
        catalog_asset_id: &str,
        number: i64,
        request: &ListFilesQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PullRequestFilesOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v0/connectors/{}/pull-requests/{}/files",
                    catalog_asset_id, number
                ),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .serialize("page_token", request.page_token.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Take a pull request out of draft, on GitHub, as the person. GitHub then asks its reviewers. One that is no draft stays as it is. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.
    ///
    /// # Arguments
    ///
    /// * `catalog_asset_id` - The GitHub catalog of the repository.
    /// * `number` - The pull request's number.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn mark_ready_for_review(
        &self,
        catalog_asset_id: &str,
        number: i64,
        options: Option<RequestOptions>,
    ) -> Result<PullRequestReadinessOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v0/connectors/{}/pull-requests/{}/ready-for-review",
                    catalog_asset_id, number
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// One page of a pull request's review threads, resolved ones included, each with the place it is on and its first 50 comments. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.
    ///
    /// # Arguments
    ///
    /// * `catalog_asset_id` - The GitHub catalog of the repository.
    /// * `number` - The pull request's number.
    /// * `limit` - How many threads.
    /// * `page_token` - The next_page_token of the page before, for the next one.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_review_threads(
        &self,
        catalog_asset_id: &str,
        number: i64,
        request: &ListReviewThreadsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PullRequestReviewThreadsOut, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "api/v0/connectors/{}/pull-requests/{}/review-threads",
                    catalog_asset_id, number
                ),
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .serialize("page_token", request.page_token.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Answer a review thread of this pull request, on GitHub, as the person. The reply is published at once. Sent once: after github_unconfirmed, read the thread before sending it again. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.
    ///
    /// # Arguments
    ///
    /// * `catalog_asset_id` - The GitHub catalog of the repository.
    /// * `number` - The pull request's number.
    /// * `thread_id` - The review thread's id, as the listing gave it.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn reply_to_review_thread(
        &self,
        catalog_asset_id: &str,
        number: i64,
        thread_id: &str,
        request: &PullRequestCommentIn,
        options: Option<RequestOptions>,
    ) -> Result<PullRequestCommentOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v0/connectors/{}/pull-requests/{}/review-threads/{}/replies",
                    catalog_asset_id, number, thread_id
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Resolve a review thread of this pull request, on GitHub, as the person. One that is resolved stays as it is. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.
    ///
    /// # Arguments
    ///
    /// * `catalog_asset_id` - The GitHub catalog of the repository.
    /// * `number` - The pull request's number.
    /// * `thread_id` - The review thread's id, as the listing gave it.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn resolve_review_thread(
        &self,
        catalog_asset_id: &str,
        number: i64,
        thread_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<PullRequestThreadStateOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v0/connectors/{}/pull-requests/{}/review-threads/{}/resolve",
                    catalog_asset_id, number, thread_id
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Open a resolved review thread of this pull request again, on GitHub, as the person. One that is open stays as it is. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.
    ///
    /// # Arguments
    ///
    /// * `catalog_asset_id` - The GitHub catalog of the repository.
    /// * `number` - The pull request's number.
    /// * `thread_id` - The review thread's id, as the listing gave it.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn unresolve_review_thread(
        &self,
        catalog_asset_id: &str,
        number: i64,
        thread_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<PullRequestThreadStateOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v0/connectors/{}/pull-requests/{}/review-threads/{}/unresolve",
                    catalog_asset_id, number, thread_id
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Submit a review of a pull request, on GitHub, as the person: approve it, request changes or comment. Name the head_sha they read so that nobody approves commits they have not seen. A review here has no comments on lines. It never merges the pull request, though an approval can let GitHub's own auto-merge go on. Sent once: after github_unconfirmed, look at the pull request before sending it again. Runs with the GitHub account the signed-in person connected to this repository, and only while they have **Pull requests in apps** turned on for it in Athena; no one else's switch counts. The person must be signed in to Athena: an API key is refused.
    ///
    /// # Arguments
    ///
    /// * `catalog_asset_id` - The GitHub catalog of the repository.
    /// * `number` - The pull request's number.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn submit_review(
        &self,
        catalog_asset_id: &str,
        number: i64,
        request: &PullRequestReviewIn,
        options: Option<RequestOptions>,
    ) -> Result<PullRequestReviewOut, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "api/v0/connectors/{}/pull-requests/{}/reviews",
                    catalog_asset_id, number
                ),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
