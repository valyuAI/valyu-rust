//! Client for interacting with the Valyu API.

use crate::batch::{
    AddBatchTasksResponse, BatchStatus, BatchStatusResponse, BatchTaskInput, BatchWaitOptions,
    CancelBatchResponse, CreateBatchRequest, CreateBatchResponse, DeepResearchBatch,
    ListBatchTasksOptions, ListBatchTasksResponse, ListBatchesResponse,
};
use crate::datasources::{DatasourcesCategoriesResponse, DatasourcesListResponse};
use crate::error::{
    FieldError, ProblemDetail, RateLimitDetail, RateLimitEndpoint, Result, ValyuError,
};
use crate::monitor::{
    Monitor, MonitorAlert, MonitorAlertsListOptions, MonitorAlertsListResponse,
    MonitorCreateRequest, MonitorDeleteResponse, MonitorFeedback, MonitorFeedbackDeleteResponse,
    MonitorFeedbackListResponse, MonitorFeedbackRequest, MonitorListOptions, MonitorListResponse,
    MonitorUpdateRequest, MonitorWebhookTestResponse,
};
use crate::types::{
    AnswerRequest, AnswerResponse, ContentsAsyncJobResponse, ContentsJobResponse,
    ContentsJobStatus, ContentsJobWaitOptions, ContentsRequest, ContentsResponse,
    DeepResearchAssetResponse, DeepResearchCreateRequest, DeepResearchCreateResponse,
    DeepResearchListResponse, DeepResearchOperationResponse, DeepResearchRespondResponse,
    DeepResearchStatus, DeepResearchStatusResponse, DeepResearchTogglePublicResponse,
    DeepSearchRequest, DeepSearchResponse, FeedbackRequest, FeedbackResponse, FeedbackSentiment,
};
use crate::workflows::{
    Workflow, WorkflowCreateRequest, WorkflowDeleteResponse, WorkflowPreviewRequest,
    WorkflowPreviewResponse, WorkflowUpdateRequest, WorkflowVersionsResponse, WorkflowsListOptions,
    WorkflowsListResponse,
};
use reqwest::header::HeaderMap;
use reqwest::Method;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::time::{Duration, Instant};

/// Base URL for the Valyu API.
const API_BASE_URL: &str = "https://api.valyu.ai/v1";

/// Crate version sent in SDK metadata headers.
const SDK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Default number of automatic retries on HTTP 429 rate-limit responses.
const DEFAULT_MAX_RATE_LIMIT_RETRIES: u32 = 2;

/// Maximum seconds to sleep on a single 429 retry.
const MAX_RETRY_AFTER_SECS: u64 = 60;

/// Client for interacting with the Valyu API.
///
/// # Example
///
/// ```no_run
/// use valyu::ValyuClient;
///
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let client = ValyuClient::new("your-api-key");
///     let response = client.search("quantum computing").await?;
///     println!("Found {} results", response.results.as_ref().map(|r| r.len()).unwrap_or(0));
///     Ok(())
/// }
/// ```
#[derive(Debug, Clone)]
pub struct ValyuClient {
    api_key: String,
    client: reqwest::Client,
    base_url: String,
    max_rate_limit_retries: u32,
}

impl ValyuClient {
    /// Create a new Valyu client with an API key.
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            client: reqwest::Client::new(),
            base_url: API_BASE_URL.to_string(),
            max_rate_limit_retries: DEFAULT_MAX_RATE_LIMIT_RETRIES,
        }
    }

    /// Create a new Valyu client reading the API key from the `VALYU_API_KEY` environment variable.
    pub fn from_env() -> Result<Self> {
        let key = std::env::var("VALYU_API_KEY").map_err(|_| ValyuError::InvalidApiKey)?;
        if key.trim().is_empty() {
            return Err(ValyuError::InvalidApiKey);
        }
        Ok(Self::new(key))
    }

    /// Create a new Valyu client with a custom base URL (useful for testing or staging).
    pub fn with_base_url(api_key: impl Into<String>, base_url: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
            client: reqwest::Client::new(),
            base_url: base_url.into().trim_end_matches('/').to_string(),
            max_rate_limit_retries: DEFAULT_MAX_RATE_LIMIT_RETRIES,
        }
    }

    /// Create a new Valyu client with a custom `reqwest::Client`.
    pub fn with_client(api_key: impl Into<String>, client: reqwest::Client) -> Self {
        Self {
            api_key: api_key.into(),
            client,
            base_url: API_BASE_URL.to_string(),
            max_rate_limit_retries: DEFAULT_MAX_RATE_LIMIT_RETRIES,
        }
    }

    /// Configure how many times to automatically retry HTTP 429 responses (default: 2; 0 disables).
    pub fn with_max_rate_limit_retries(mut self, max_retries: u32) -> Self {
        self.max_rate_limit_retries = max_retries;
        self
    }

    // -------------------------------------------------------------------------
    // Internal HTTP helpers
    // -------------------------------------------------------------------------

    fn request(&self, method: Method, url: &str) -> reqwest::RequestBuilder {
        self.client
            .request(method, url)
            .header("x-api-key", &self.api_key)
            .header("User-Agent", format!("valyu-rust/{SDK_VERSION}"))
            .header("X-Valyu-SDK", "valyu-rust")
            .header("X-Valyu-SDK-Version", SDK_VERSION)
    }

    async fn send_with_retry<F>(&self, mut build: F) -> Result<(u16, HeaderMap, Vec<u8>)>
    where
        F: FnMut() -> reqwest::RequestBuilder,
    {
        let mut attempt: u32 = 0;
        loop {
            let response = build().send().await?;
            let status = response.status().as_u16();
            let headers = response.headers().clone();
            let bytes = response.bytes().await?.to_vec();

            if status == 429 && attempt < self.max_rate_limit_retries {
                let wait_secs = parse_rate_limit_detail(&headers, &bytes)
                    .map(|d| d.retry_after)
                    .unwrap_or(1)
                    .min(MAX_RETRY_AFTER_SECS);
                if wait_secs > 0 {
                    tokio::time::sleep(Duration::from_secs(wait_secs)).await;
                }
                attempt += 1;
                continue;
            }
            return Ok((status, headers, bytes));
        }
    }

    fn map_standard_error(status: u16, headers: &HeaderMap, body: &[u8]) -> ValyuError {
        let text = String::from_utf8_lossy(body).to_string();
        match status {
            400 => ValyuError::InvalidRequest(extract_error_message(&text)),
            401 | 403 => ValyuError::InvalidApiKey,
            429 => match parse_rate_limit_detail(headers, body) {
                Some(detail) => ValyuError::RateLimitWithDetail(Box::new(detail)),
                None => ValyuError::RateLimitExceeded,
            },
            503 => ValyuError::ServiceUnavailable,
            _ => ValyuError::ApiError(format!("HTTP {status}: {}", extract_error_message(&text))),
        }
    }

    fn map_monitor_error(status: u16, headers: &HeaderMap, body: &[u8]) -> ValyuError {
        let parsed: Option<serde_json::Value> = serde_json::from_slice(body).ok();
        let detail = parsed
            .as_ref()
            .and_then(|v| {
                v.get("detail")
                    .or_else(|| v.get("message"))
                    .or_else(|| v.get("error"))
                    .and_then(|s| s.as_str())
                    .map(String::from)
            })
            .unwrap_or_else(|| {
                let raw = String::from_utf8_lossy(body);
                if raw.trim().is_empty() {
                    format!("HTTP {status}")
                } else {
                    raw.to_string()
                }
            });

        let code = parsed
            .as_ref()
            .and_then(|v| v.get("code"))
            .and_then(|s| s.as_str())
            .map(String::from);
        let hint = parsed
            .as_ref()
            .and_then(|v| v.get("hint"))
            .and_then(|s| s.as_str())
            .map(String::from);
        let retryable = parsed
            .as_ref()
            .and_then(|v| v.get("retryable"))
            .and_then(|b| b.as_bool());
        let request_id = parsed
            .as_ref()
            .and_then(|v| v.get("instance"))
            .and_then(|s| s.as_str())
            .map(String::from)
            .or_else(|| {
                headers
                    .get("x-valyu-tx-id")
                    .and_then(|h| h.to_str().ok())
                    .map(String::from)
            });
        let field_errors = parsed
            .as_ref()
            .and_then(|v| v.get("field_errors"))
            .and_then(|fe| serde_json::from_value::<Vec<FieldError>>(fe.clone()).ok());
        let recovery = parsed.as_ref().and_then(|v| v.get("recovery")).cloned();
        let rate_limit = if status == 429 {
            parse_rate_limit_detail(headers, body)
        } else {
            None
        };

        ValyuError::Problem(Box::new(ProblemDetail {
            status,
            code,
            detail,
            hint,
            retryable,
            request_id,
            field_errors,
            recovery,
            rate_limit,
        }))
    }

    fn parse_json<T: DeserializeOwned>(body: &[u8]) -> Result<T> {
        serde_json::from_slice(body)
            .map_err(|e| ValyuError::ParseError(format!("Failed to parse API response: {e}")))
    }

    // -------------------------------------------------------------------------
    // Search & Feedback API
    // -------------------------------------------------------------------------

    /// Perform a search query with full control over request parameters (`POST /v1/search`).
    pub async fn deep_search(&self, request: &DeepSearchRequest) -> Result<DeepSearchResponse> {
        let url = format!("{}/search", self.base_url);
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url).json(request))
            .await?;

        if status != 200 && status != 206 {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }

        let search_response: DeepSearchResponse = Self::parse_json(&bytes)?;
        if !search_response.success {
            return Err(ValyuError::ApiError(
                search_response
                    .error
                    .unwrap_or_else(|| "API request was not successful".to_string()),
            ));
        }
        Ok(search_response)
    }

    /// Convenience method to perform a simple search with default settings.
    pub async fn search(&self, query: impl Into<String>) -> Result<DeepSearchResponse> {
        let request = DeepSearchRequest::new(query);
        self.deep_search(&request).await
    }

    /// Submit feedback for a search transaction (`POST /v1/feedback`).
    pub async fn feedback(
        &self,
        tx_id: impl Into<String>,
        feedback: Option<String>,
        sentiment: Option<FeedbackSentiment>,
    ) -> Result<FeedbackResponse> {
        let url = format!("{}/feedback", self.base_url);
        let payload = FeedbackRequest {
            tx_id: tx_id.into(),
            feedback,
            sentiment,
        };
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url).json(&payload))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        Self::parse_json(&bytes)
    }

    // -------------------------------------------------------------------------
    // Contents API (sync & async)
    // -------------------------------------------------------------------------

    /// Extract and process content from URLs synchronously (`POST /v1/contents`).
    pub async fn contents(&self, request: &ContentsRequest) -> Result<ContentsResponse> {
        let url = format!("{}/contents", self.base_url);
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url).json(request))
            .await?;

        match status {
            200 | 206 => {}
            402 => return Err(ValyuError::ApiError("Insufficient credits".to_string())),
            422 => {
                return Err(ValyuError::ApiError(
                    "All URLs failed processing".to_string(),
                ))
            }
            _ => return Err(Self::map_standard_error(status, &headers, &bytes)),
        }

        let contents_response: ContentsResponse = Self::parse_json(&bytes)?;
        if !contents_response.success {
            return Err(ValyuError::ApiError(
                contents_response
                    .error
                    .unwrap_or_else(|| "Contents API request was not successful".to_string()),
            ));
        }
        Ok(contents_response)
    }

    /// Start an asynchronous Contents extraction job (`POST /v1/contents` with `async: true`).
    pub async fn contents_async(
        &self,
        request: &ContentsRequest,
    ) -> Result<ContentsAsyncJobResponse> {
        let mut async_req = request.clone();
        async_req.is_async = Some(true);

        let url = format!("{}/contents", self.base_url);
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url).json(&async_req))
            .await?;

        if status != 202 && status != 200 {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }

        let mut job: ContentsAsyncJobResponse = Self::parse_json(&bytes)?;
        job.success = true;
        Ok(job)
    }

    /// Get status and results for an async Contents job (`GET /v1/contents/jobs/{job_id}`).
    pub async fn get_contents_job(&self, job_id: impl AsRef<str>) -> Result<ContentsJobResponse> {
        let url = format!(
            "{}/contents/jobs/{}",
            self.base_url,
            urlencoding::encode(job_id.as_ref())
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::GET, &url))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }

        let mut job: ContentsJobResponse = Self::parse_json(&bytes)?;
        job.success = true;
        Ok(job)
    }

    /// Poll an async Contents job until it reaches `completed`, `partial`, or `failed`.
    pub async fn wait_for_contents_job(
        &self,
        job_id: impl AsRef<str>,
        options: Option<&ContentsJobWaitOptions>,
    ) -> Result<ContentsJobResponse> {
        let opts = options.cloned().unwrap_or_default();
        let start = Instant::now();
        let max_duration = Duration::from_secs(opts.max_wait_secs);
        let poll_duration = Duration::from_secs(opts.poll_interval_secs);

        loop {
            let job = self.get_contents_job(job_id.as_ref()).await?;
            match job.status {
                ContentsJobStatus::Completed | ContentsJobStatus::Partial => return Ok(job),
                ContentsJobStatus::Failed => {
                    return Err(ValyuError::ApiError(
                        job.error
                            .unwrap_or_else(|| "Contents job failed".to_string()),
                    ));
                }
                ContentsJobStatus::Pending | ContentsJobStatus::Processing => {
                    if start.elapsed() > max_duration {
                        return Err(ValyuError::ApiError(format!(
                            "Maximum wait time of {} seconds exceeded",
                            opts.max_wait_secs
                        )));
                    }
                    tokio::time::sleep(poll_duration).await;
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Answer API
    // -------------------------------------------------------------------------

    /// Get an AI-powered answer with automatic source retrieval (`POST /v1/answer`).
    pub async fn answer(&self, request: &AnswerRequest) -> Result<AnswerResponse> {
        let url = format!("{}/answer", self.base_url);
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url).json(request))
            .await?;

        if status != 200 {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }

        let answer_response: AnswerResponse = Self::parse_json(&bytes)?;
        if !answer_response.success {
            return Err(ValyuError::ApiError(answer_response.error.unwrap_or_else(
                || "Answer API request was not successful".to_string(),
            )));
        }
        Ok(answer_response)
    }

    /// Convenience method to ask a simple question with default settings.
    pub async fn ask(&self, query: impl Into<String>) -> Result<AnswerResponse> {
        let request = AnswerRequest::new(query);
        self.answer(&request).await
    }

    // -------------------------------------------------------------------------
    // DeepResearch API
    // -------------------------------------------------------------------------

    /// Create a new DeepResearch task (`POST /v1/deepresearch/tasks`).
    pub async fn deepresearch_create(
        &self,
        request: &DeepResearchCreateRequest,
    ) -> Result<DeepResearchCreateResponse> {
        let url = format!("{}/deepresearch/tasks", self.base_url);
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url).json(request))
            .await?;

        if status != 200 && status != 201 {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }

        let mut resp: DeepResearchCreateResponse = Self::parse_json(&bytes)?;
        if resp.mode.is_none() {
            resp.mode = resp.research_mode.clone().or_else(|| resp.model.clone());
        }
        if resp.deepresearch_id.is_some() {
            resp.success = true;
        }
        if !resp.success {
            return Err(ValyuError::ApiError(
                resp.error
                    .unwrap_or_else(|| "DeepResearch create failed".to_string()),
            ));
        }
        Ok(resp)
    }

    /// Get status and results of a DeepResearch task (`GET /v1/deepresearch/tasks/{id}/status`).
    pub async fn deepresearch_status(
        &self,
        task_id: impl AsRef<str>,
    ) -> Result<DeepResearchStatusResponse> {
        let url = format!(
            "{}/deepresearch/tasks/{}/status",
            self.base_url,
            urlencoding::encode(task_id.as_ref())
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::GET, &url))
            .await?;

        if status != 200 {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }

        let mut resp: DeepResearchStatusResponse = Self::parse_json(&bytes)?;
        if resp.mode.is_none() {
            resp.mode = resp.research_mode.clone();
        }
        if resp.deepresearch_id.is_some() || resp.status.is_some() {
            resp.success = true;
        }
        Ok(resp)
    }

    /// Wait for a DeepResearch task to reach a terminal state (`completed`, `failed`, `cancelled`).
    pub async fn deepresearch_wait(
        &self,
        task_id: impl AsRef<str>,
        poll_interval_secs: u64,
        max_wait_secs: u64,
    ) -> Result<DeepResearchStatusResponse> {
        let task_id = task_id.as_ref();
        let start = Instant::now();
        let max_duration = Duration::from_secs(max_wait_secs);
        let poll_duration = Duration::from_secs(poll_interval_secs);

        loop {
            let status = self.deepresearch_status(task_id).await?;
            match &status.status {
                Some(DeepResearchStatus::Completed) => return Ok(status),
                Some(DeepResearchStatus::Failed) => {
                    return Err(ValyuError::ApiError(
                        status.error.unwrap_or_else(|| "Task failed".to_string()),
                    ));
                }
                Some(DeepResearchStatus::Cancelled) => {
                    return Err(ValyuError::ApiError("Task was cancelled".to_string()));
                }
                _ => {
                    if start.elapsed() > max_duration {
                        return Err(ValyuError::ApiError(format!(
                            "Maximum wait time of {max_wait_secs} seconds exceeded"
                        )));
                    }
                    tokio::time::sleep(poll_duration).await;
                }
            }
        }
    }

    /// List DeepResearch tasks (`GET /v1/deepresearch/list`).
    pub async fn deepresearch_list(
        &self,
        api_key_id: impl AsRef<str>,
        limit: Option<u32>,
    ) -> Result<DeepResearchListResponse> {
        let mut params: Vec<(&str, String)> = Vec::new();
        if !api_key_id.as_ref().is_empty() {
            params.push(("apiKeyId", api_key_id.as_ref().to_string()));
        }
        if let Some(lim) = limit {
            params.push(("limit", lim.to_string()));
        }
        let url = format!(
            "{}/deepresearch/list{}",
            self.base_url,
            build_query(&params)
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::GET, &url))
            .await?;

        if status != 200 {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: DeepResearchListResponse = Self::parse_json(&bytes)?;
        if resp.data.is_some() {
            resp.success = true;
        }
        Ok(resp)
    }

    /// Send a follow-up instruction to a running DeepResearch task (`POST /v1/deepresearch/tasks/{id}/update`).
    pub async fn deepresearch_update(
        &self,
        task_id: impl AsRef<str>,
        instruction: impl Into<String>,
    ) -> Result<DeepResearchOperationResponse> {
        let url = format!(
            "{}/deepresearch/tasks/{}/update",
            self.base_url,
            urlencoding::encode(task_id.as_ref())
        );
        let payload = serde_json::json!({ "instruction": instruction.into() });
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url).json(&payload))
            .await?;

        if status != 200 {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: DeepResearchOperationResponse = Self::parse_json(&bytes)?;
        resp.success = true;
        Ok(resp)
    }

    /// Cancel a running DeepResearch task (`POST /v1/deepresearch/tasks/{id}/cancel`).
    pub async fn deepresearch_cancel(
        &self,
        task_id: impl AsRef<str>,
    ) -> Result<DeepResearchOperationResponse> {
        let url = format!(
            "{}/deepresearch/tasks/{}/cancel",
            self.base_url,
            urlencoding::encode(task_id.as_ref())
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url))
            .await?;

        if status != 200 {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: DeepResearchOperationResponse = Self::parse_json(&bytes)?;
        resp.success = true;
        Ok(resp)
    }

    /// Delete a DeepResearch task (`DELETE /v1/deepresearch/tasks/{id}/delete`).
    pub async fn deepresearch_delete(
        &self,
        task_id: impl AsRef<str>,
    ) -> Result<DeepResearchOperationResponse> {
        let url = format!(
            "{}/deepresearch/tasks/{}/delete",
            self.base_url,
            urlencoding::encode(task_id.as_ref())
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::DELETE, &url))
            .await?;

        if status != 200 {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: DeepResearchOperationResponse = Self::parse_json(&bytes)?;
        resp.success = true;
        Ok(resp)
    }

    /// Toggle public visibility of a DeepResearch task (`POST /v1/deepresearch/tasks/{id}/public`).
    pub async fn deepresearch_toggle_public(
        &self,
        task_id: impl AsRef<str>,
        is_public: bool,
    ) -> Result<DeepResearchTogglePublicResponse> {
        let url = format!(
            "{}/deepresearch/tasks/{}/public",
            self.base_url,
            urlencoding::encode(task_id.as_ref())
        );
        let payload = serde_json::json!({ "public": is_public });
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url).json(&payload))
            .await?;

        if status != 200 {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: DeepResearchTogglePublicResponse = Self::parse_json(&bytes)?;
        resp.success = true;
        Ok(resp)
    }

    /// Download a binary asset (image, deliverable, PDF) from a DeepResearch task
    /// (`GET /v1/deepresearch/tasks/{id}/assets/{asset_id}`).
    pub async fn deepresearch_get_assets(
        &self,
        task_id: impl AsRef<str>,
        asset_id: impl AsRef<str>,
        token: Option<&str>,
    ) -> Result<DeepResearchAssetResponse> {
        let query = match token {
            Some(t) => build_query(&[("token", t.to_string())]),
            None => String::new(),
        };
        let url = format!(
            "{}/deepresearch/tasks/{}/assets/{}{}",
            self.base_url,
            urlencoding::encode(task_id.as_ref()),
            urlencoding::encode(asset_id.as_ref()),
            query
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| {
                let mut req = self
                    .client
                    .request(Method::GET, &url)
                    .header("User-Agent", format!("valyu-rust/{SDK_VERSION}"))
                    .header("X-Valyu-SDK", "valyu-rust")
                    .header("X-Valyu-SDK-Version", SDK_VERSION);
                if token.is_none() {
                    req = req.header("x-api-key", &self.api_key);
                }
                req
            })
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }

        let content_type = headers
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("application/octet-stream")
            .to_string();

        Ok(DeepResearchAssetResponse {
            data: bytes,
            content_type,
        })
    }

    /// Respond to a human-in-the-loop (HITL) checkpoint on a paused task
    /// (`POST /v1/deepresearch/tasks/{id}/respond`).
    pub async fn deepresearch_respond(
        &self,
        task_id: impl AsRef<str>,
        interaction_id: impl Into<String>,
        response: serde_json::Value,
    ) -> Result<DeepResearchRespondResponse> {
        let url = format!(
            "{}/deepresearch/tasks/{}/respond",
            self.base_url,
            urlencoding::encode(task_id.as_ref())
        );
        let payload = serde_json::json!({
            "interaction_id": interaction_id.into(),
            "response": response,
        });
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url).json(&payload))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: DeepResearchRespondResponse = Self::parse_json(&bytes)?;
        resp.success = true;
        Ok(resp)
    }

    /// Convenience method: create a DeepResearch task and wait for completion.
    pub async fn research(
        &self,
        query: impl Into<String>,
        poll_interval_secs: u64,
        max_wait_secs: u64,
    ) -> Result<DeepResearchStatusResponse> {
        let request = DeepResearchCreateRequest::new(query);
        let created = self.deepresearch_create(&request).await?;
        let task_id = created
            .deepresearch_id
            .ok_or_else(|| ValyuError::ApiError("No task ID returned".to_string()))?;
        self.deepresearch_wait(&task_id, poll_interval_secs, max_wait_secs)
            .await
    }

    // -------------------------------------------------------------------------
    // Batch API
    // -------------------------------------------------------------------------

    /// Create a new DeepResearch batch (`POST /v1/deepresearch/batches`).
    pub async fn batch_create(&self, request: &CreateBatchRequest) -> Result<CreateBatchResponse> {
        let url = format!("{}/deepresearch/batches", self.base_url);
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url).json(request))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: CreateBatchResponse = Self::parse_json(&bytes)?;
        resp.success = true;
        Ok(resp)
    }

    /// Get status and counts for a batch (`GET /v1/deepresearch/batches/{batch_id}`).
    pub async fn batch_status(&self, batch_id: impl AsRef<str>) -> Result<BatchStatusResponse> {
        let url = format!(
            "{}/deepresearch/batches/{}",
            self.base_url,
            urlencoding::encode(batch_id.as_ref())
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::GET, &url))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: BatchStatusResponse = Self::parse_json(&bytes)?;
        resp.success = true;
        Ok(resp)
    }

    /// Add tasks to an existing batch (`POST /v1/deepresearch/batches/{batch_id}/tasks`).
    pub async fn batch_add_tasks(
        &self,
        batch_id: impl AsRef<str>,
        tasks: &[BatchTaskInput],
    ) -> Result<AddBatchTasksResponse> {
        let url = format!(
            "{}/deepresearch/batches/{}/tasks",
            self.base_url,
            urlencoding::encode(batch_id.as_ref())
        );
        let payload = serde_json::json!({ "tasks": tasks });
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url).json(&payload))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: AddBatchTasksResponse = Self::parse_json(&bytes)?;
        resp.success = true;
        Ok(resp)
    }

    /// List tasks belonging to a batch (`GET /v1/deepresearch/batches/{batch_id}/tasks`).
    pub async fn batch_list_tasks(
        &self,
        batch_id: impl AsRef<str>,
        options: Option<&ListBatchTasksOptions>,
    ) -> Result<ListBatchTasksResponse> {
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(opts) = options {
            if let Some(st) = &opts.status {
                if let Ok(s) = serde_json::to_string(st) {
                    params.push(("status", s.trim_matches('"').to_string()));
                }
            }
            if let Some(limit) = opts.limit {
                params.push(("limit", limit.to_string()));
            }
            if let Some(last_key) = &opts.last_key {
                params.push(("last_key", last_key.clone()));
            }
            if let Some(include_output) = opts.include_output {
                params.push(("include_output", include_output.to_string()));
            }
        }
        let url = format!(
            "{}/deepresearch/batches/{}/tasks{}",
            self.base_url,
            urlencoding::encode(batch_id.as_ref()),
            build_query(&params)
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::GET, &url))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: ListBatchTasksResponse = Self::parse_json(&bytes)?;
        resp.success = true;
        Ok(resp)
    }

    /// Cancel a batch (`POST /v1/deepresearch/batches/{batch_id}/cancel`).
    pub async fn batch_cancel(&self, batch_id: impl AsRef<str>) -> Result<CancelBatchResponse> {
        let url = format!(
            "{}/deepresearch/batches/{}/cancel",
            self.base_url,
            urlencoding::encode(batch_id.as_ref())
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: CancelBatchResponse = Self::parse_json(&bytes)?;
        resp.success = true;
        Ok(resp)
    }

    /// List batches (`GET /v1/deepresearch/batches`).
    pub async fn batch_list(&self, limit: Option<u32>) -> Result<ListBatchesResponse> {
        let query = match limit {
            Some(l) => build_query(&[("limit", l.to_string())]),
            None => String::new(),
        };
        let url = format!("{}/deepresearch/batches{query}", self.base_url);
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::GET, &url))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: ListBatchesResponse = Self::parse_json(&bytes)?;
        resp.success = true;
        Ok(resp)
    }

    /// Poll a batch until it reaches `completed`, `completed_with_errors`, or `cancelled`.
    pub async fn batch_wait(
        &self,
        batch_id: impl AsRef<str>,
        options: Option<&BatchWaitOptions>,
    ) -> Result<DeepResearchBatch> {
        let opts = options.cloned().unwrap_or_default();
        let start = Instant::now();
        let max_duration = Duration::from_secs(opts.max_wait_secs);
        let poll_duration = Duration::from_secs(opts.poll_interval_secs);

        loop {
            let status_resp = self.batch_status(batch_id.as_ref()).await?;
            let batch = status_resp.batch.ok_or_else(|| {
                ValyuError::ParseError("Missing batch object in status response".into())
            })?;
            match batch.status {
                BatchStatus::Completed
                | BatchStatus::CompletedWithErrors
                | BatchStatus::Cancelled => return Ok(batch),
                BatchStatus::Open | BatchStatus::Processing => {
                    if start.elapsed() > max_duration {
                        return Err(ValyuError::ApiError(format!(
                            "Maximum wait time of {} seconds exceeded",
                            opts.max_wait_secs
                        )));
                    }
                    tokio::time::sleep(poll_duration).await;
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Datasources API
    // -------------------------------------------------------------------------

    /// List available datasources, optionally filtered by category (`GET /v1/datasources`).
    pub async fn datasources_list(
        &self,
        category: Option<&str>,
    ) -> Result<DatasourcesListResponse> {
        let query = match category {
            Some(c) => build_query(&[("category", c.to_string())]),
            None => String::new(),
        };
        let url = format!("{}/datasources{query}", self.base_url);
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::GET, &url))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: DatasourcesListResponse = Self::parse_json(&bytes)?;
        resp.success = true;
        Ok(resp)
    }

    /// List available datasource categories (`GET /v1/datasources/categories`).
    pub async fn datasources_categories(&self) -> Result<DatasourcesCategoriesResponse> {
        let url = format!("{}/datasources/categories", self.base_url);
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::GET, &url))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        let mut resp: DatasourcesCategoriesResponse = Self::parse_json(&bytes)?;
        resp.success = true;
        Ok(resp)
    }

    // -------------------------------------------------------------------------
    // Workflows API
    // -------------------------------------------------------------------------

    /// List workflows available to your organization (`GET /v1/workflows`).
    pub async fn workflows_list(
        &self,
        options: Option<&WorkflowsListOptions>,
    ) -> Result<WorkflowsListResponse> {
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(opts) = options {
            if let Some(v) = &opts.vertical {
                params.push(("vertical", v.clone()));
            }
            if let Some(s) = &opts.scope {
                params.push(("scope", s.clone()));
            }
            if let Some(q) = &opts.q {
                params.push(("q", q.clone()));
            }
            if let Some(tags) = &opts.tags {
                if !tags.is_empty() {
                    params.push(("tags", tags.join(",")));
                }
            }
            if let Some(limit) = opts.limit {
                params.push(("limit", limit.to_string()));
            }
            if opts.expand == Some(true) {
                params.push(("expand", "true".to_string()));
            }
        }
        let url = format!("{}/workflows{}", self.base_url, build_query(&params));
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::GET, &url))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        Self::parse_json(&bytes)
    }

    /// Get a workflow's full detail including its template (`GET /v1/workflows/{slug}`).
    pub async fn workflows_get(
        &self,
        slug: impl AsRef<str>,
        version: Option<u32>,
    ) -> Result<Workflow> {
        let query = match version {
            Some(v) => build_query(&[("version", v.to_string())]),
            None => String::new(),
        };
        let url = format!(
            "{}/workflows/{}{}",
            self.base_url,
            urlencoding::encode(slug.as_ref()),
            query
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::GET, &url))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        Self::parse_json(&bytes)
    }

    /// List a workflow's version history (`GET /v1/workflows/{slug}/versions`).
    pub async fn workflows_versions(
        &self,
        slug: impl AsRef<str>,
    ) -> Result<WorkflowVersionsResponse> {
        let url = format!(
            "{}/workflows/{}/versions",
            self.base_url,
            urlencoding::encode(slug.as_ref())
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::GET, &url))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        Self::parse_json(&bytes)
    }

    /// Resolve a workflow template with variables without creating a task (`POST /v1/workflows/{slug}/preview`).
    pub async fn workflows_preview(
        &self,
        slug: impl AsRef<str>,
        request: &WorkflowPreviewRequest,
    ) -> Result<WorkflowPreviewResponse> {
        let url = format!(
            "{}/workflows/{}/preview",
            self.base_url,
            urlencoding::encode(slug.as_ref())
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url).json(request))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        Self::parse_json(&bytes)
    }

    /// Create a new organization workflow (`POST /v1/workflows`).
    pub async fn workflows_create(&self, request: &WorkflowCreateRequest) -> Result<Workflow> {
        let url = format!("{}/workflows", self.base_url);
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::POST, &url).json(request))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        Self::parse_json(&bytes)
    }

    /// Update an organization workflow's metadata or publish a new version (`PATCH /v1/workflows/{slug}`).
    pub async fn workflows_update(
        &self,
        slug: impl AsRef<str>,
        request: &WorkflowUpdateRequest,
    ) -> Result<Workflow> {
        let url = format!(
            "{}/workflows/{}",
            self.base_url,
            urlencoding::encode(slug.as_ref())
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::PATCH, &url).json(request))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        Self::parse_json(&bytes)
    }

    /// Soft-delete an organization workflow (`DELETE /v1/workflows/{slug}`).
    pub async fn workflows_delete(&self, slug: impl AsRef<str>) -> Result<WorkflowDeleteResponse> {
        let url = format!(
            "{}/workflows/{}",
            self.base_url,
            urlencoding::encode(slug.as_ref())
        );
        let (status, headers, bytes) = self
            .send_with_retry(|| self.request(Method::DELETE, &url))
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_standard_error(status, &headers, &bytes));
        }
        Self::parse_json(&bytes)
    }

    // -------------------------------------------------------------------------
    // Monitor API
    // -------------------------------------------------------------------------

    fn monitor_url(&self, segments: &[&str], query: &[(&str, String)]) -> String {
        let mut url = format!("{}/monitor", self.base_url);
        for segment in segments {
            url.push('/');
            url.push_str(&urlencoding::encode(segment));
        }
        url.push_str(&build_query(query));
        url
    }

    /// Send a Monitor API request and parse the JSON response, mapping errors to
    /// [`ValyuError::Problem`].
    async fn monitor_send<T, B>(&self, method: Method, url: &str, body: Option<&B>) -> Result<T>
    where
        T: DeserializeOwned,
        B: Serialize + ?Sized,
    {
        let (status, headers, bytes) = self
            .send_with_retry(|| {
                let request = self.request(method.clone(), url);
                match body {
                    Some(body) => request.json(body),
                    None => request,
                }
            })
            .await?;

        if !(200..300).contains(&status) {
            return Err(Self::map_monitor_error(status, &headers, &bytes));
        }
        Self::parse_json(&bytes)
    }

    /// Create a monitor (`POST /v1/monitor`).
    ///
    /// The response includes `webhook_secret` when `webhook_url` is set; it is only returned once.
    /// Any API key can create a monitor, including a budget-capped one: the monitor's spend
    /// counts against the cap of the key that created it. Returns `402` with code
    /// `spend_cap_reached` (raise the key's spend cap) or `insufficient_credits` (top up)
    /// when today's charge cannot be paid.
    pub async fn monitor_create(&self, request: &MonitorCreateRequest) -> Result<Monitor> {
        let url = self.monitor_url(&[], &[]);
        self.monitor_send(Method::POST, &url, Some(request)).await
    }

    /// List your organization's monitors, newest first (`GET /v1/monitor`).
    pub async fn monitor_list(
        &self,
        options: Option<&MonitorListOptions>,
    ) -> Result<MonitorListResponse> {
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(opts) = options {
            if let Some(limit) = opts.limit {
                params.push(("limit", limit.to_string()));
            }
            if let Some(offset) = opts.offset {
                params.push(("offset", offset.to_string()));
            }
        }
        let url = self.monitor_url(&[], &params);
        self.monitor_send(Method::GET, &url, NO_BODY).await
    }

    /// Read one monitor (`GET /v1/monitor/{id}`). Never includes `webhook_secret`.
    pub async fn monitor_get(&self, monitor_id: impl AsRef<str>) -> Result<Monitor> {
        let url = self.monitor_url(&[monitor_id.as_ref()], &[]);
        self.monitor_send(Method::GET, &url, NO_BODY).await
    }

    /// Update a monitor (`PATCH /v1/monitor/{id}`). Only the fields set on `request` change.
    pub async fn monitor_update(
        &self,
        monitor_id: impl AsRef<str>,
        request: &MonitorUpdateRequest,
    ) -> Result<Monitor> {
        let url = self.monitor_url(&[monitor_id.as_ref()], &[]);
        self.monitor_send(Method::PATCH, &url, Some(request)).await
    }

    /// Pause a monitor (`PATCH /v1/monitor/{id}` with `{"active": false}`).
    ///
    /// A paused monitor is not matched or charged; its `starting` and `scheduled`
    /// alerts become `skipped`.
    pub async fn monitor_pause(&self, monitor_id: impl AsRef<str>) -> Result<Monitor> {
        self.monitor_update(monitor_id, &MonitorUpdateRequest::new().with_active(false))
            .await
    }

    /// Resume a paused monitor (`PATCH /v1/monitor/{id}` with `{"active": true}`).
    ///
    /// Returns `402` with code `spend_cap_reached` (raise the creating key's spend cap) or
    /// `insufficient_credits` (top up) when today's charge cannot be paid.
    pub async fn monitor_resume(&self, monitor_id: impl AsRef<str>) -> Result<Monitor> {
        self.monitor_update(monitor_id, &MonitorUpdateRequest::new().with_active(true))
            .await
    }

    /// Delete a monitor (`DELETE /v1/monitor/{id}`). Its alerts remain listed with `monitor_id: None`.
    pub async fn monitor_delete(
        &self,
        monitor_id: impl AsRef<str>,
    ) -> Result<MonitorDeleteResponse> {
        let url = self.monitor_url(&[monitor_id.as_ref()], &[]);
        self.monitor_send(Method::DELETE, &url, NO_BODY).await
    }

    /// Send one signed `monitor.test` event to the monitor's webhook (`POST /v1/monitor/{id}/webhook/test`).
    pub async fn monitor_test_webhook(
        &self,
        monitor_id: impl AsRef<str>,
    ) -> Result<MonitorWebhookTestResponse> {
        let url = self.monitor_url(&[monitor_id.as_ref(), "webhook", "test"], &[]);
        self.monitor_send(Method::POST, &url, Some(&EmptyBody {}))
            .await
    }

    /// Rotate the monitor's webhook signing secret (`POST /v1/monitor/{id}/webhook/rotate`).
    ///
    /// The returned monitor carries the new `webhook_secret`; the old one stops working at once.
    pub async fn monitor_rotate_webhook_secret(
        &self,
        monitor_id: impl AsRef<str>,
    ) -> Result<Monitor> {
        let url = self.monitor_url(&[monitor_id.as_ref(), "webhook", "rotate"], &[]);
        self.monitor_send(Method::POST, &url, Some(&EmptyBody {}))
            .await
    }

    /// List matched monitor alerts, newest first (`GET /v1/monitor/alerts`).
    pub async fn monitor_alerts_list(
        &self,
        options: Option<&MonitorAlertsListOptions>,
    ) -> Result<MonitorAlertsListResponse> {
        let mut params: Vec<(&str, String)> = Vec::new();
        if let Some(opts) = options {
            if let Some(id) = &opts.monitor_id {
                params.push(("monitor_id", id.clone()));
            }
            if let Some(st) = &opts.status {
                params.push(("status", st.as_str().to_string()));
            }
            if let Some(since) = &opts.since {
                params.push(("since", since.clone()));
            }
            if let Some(until) = &opts.until {
                params.push(("until", until.clone()));
            }
            if let Some(limit) = opts.limit {
                params.push(("limit", limit.to_string()));
            }
            if let Some(offset) = opts.offset {
                params.push(("offset", offset.to_string()));
            }
        }
        let url = self.monitor_url(&["alerts"], &params);
        self.monitor_send(Method::GET, &url, NO_BODY).await
    }

    /// Read a single monitor alert (`GET /v1/monitor/alerts/{alert_id}`).
    pub async fn monitor_alerts_get(&self, alert_id: impl AsRef<str>) -> Result<MonitorAlert> {
        let url = self.monitor_url(&["alerts", alert_id.as_ref()], &[]);
        self.monitor_send(Method::GET, &url, NO_BODY).await
    }

    /// Submit feedback on a monitor alert (`POST /v1/monitor/alerts/{alert_id}/feedback`).
    ///
    /// Replaces any feedback already given for the alert.
    pub async fn monitor_feedback_submit(
        &self,
        alert_id: impl AsRef<str>,
        request: &MonitorFeedbackRequest,
    ) -> Result<MonitorFeedback> {
        let url = self.monitor_url(&["alerts", alert_id.as_ref(), "feedback"], &[]);
        self.monitor_send(Method::POST, &url, Some(request)).await
    }

    /// Read feedback for a monitor alert (`GET /v1/monitor/alerts/{alert_id}/feedback`).
    pub async fn monitor_feedback_get(
        &self,
        alert_id: impl AsRef<str>,
    ) -> Result<Option<MonitorFeedback>> {
        #[derive(serde::Deserialize)]
        struct Wrapper {
            feedback: Option<MonitorFeedback>,
        }
        let url = self.monitor_url(&["alerts", alert_id.as_ref(), "feedback"], &[]);
        let wrapper: Wrapper = self.monitor_send(Method::GET, &url, NO_BODY).await?;
        Ok(wrapper.feedback)
    }

    /// Delete feedback for a monitor alert (`DELETE /v1/monitor/alerts/{alert_id}/feedback`).
    pub async fn monitor_feedback_delete(
        &self,
        alert_id: impl AsRef<str>,
    ) -> Result<MonitorFeedbackDeleteResponse> {
        let url = self.monitor_url(&["alerts", alert_id.as_ref(), "feedback"], &[]);
        self.monitor_send(Method::DELETE, &url, NO_BODY).await
    }

    /// List feedback entries for a monitor, newest first (`GET /v1/monitor/{monitor_id}/feedback`).
    ///
    /// `limit` defaults to 100 server-side (at most 1,000).
    pub async fn monitor_feedback_list(
        &self,
        monitor_id: impl AsRef<str>,
        limit: Option<u32>,
    ) -> Result<MonitorFeedbackListResponse> {
        let params: Vec<(&str, String)> = limit
            .map(|l| vec![("limit", l.to_string())])
            .unwrap_or_default();
        let url = self.monitor_url(&[monitor_id.as_ref(), "feedback"], &params);
        self.monitor_send(Method::GET, &url, NO_BODY).await
    }
}

/// `{}` request body for Monitor `POST` routes that take no input.
#[derive(Serialize)]
struct EmptyBody {}

/// Typed `None` body for Monitor routes without a request body.
const NO_BODY: Option<&EmptyBody> = None;

fn build_query(params: &[(&str, String)]) -> String {
    if params.is_empty() {
        return String::new();
    }
    let encoded: Vec<String> = params
        .iter()
        .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
        .collect();
    format!("?{}", encoded.join("&"))
}

fn extract_error_message(body: &str) -> String {
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(msg) = v
            .get("detail")
            .or_else(|| v.get("message"))
            .or_else(|| v.get("error"))
            .and_then(|s| s.as_str())
        {
            return msg.to_string();
        }
    }
    if body.trim().is_empty() {
        "Unknown error".to_string()
    } else {
        body.to_string()
    }
}

fn parse_rate_limit_detail(headers: &HeaderMap, body: &[u8]) -> Option<RateLimitDetail> {
    let parsed: Option<serde_json::Value> = serde_json::from_slice(body).ok();
    let header_retry = headers
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.trim().parse::<u64>().ok());
    let body_retry = parsed
        .as_ref()
        .and_then(|v| v.get("retry_after"))
        .and_then(|n| n.as_u64().or_else(|| n.as_f64().map(|f| f.ceil() as u64)));

    let retry_after = body_retry.or(header_retry)?;
    let plan = parsed
        .as_ref()
        .and_then(|v| v.get("plan"))
        .and_then(|s| s.as_str())
        .map(String::from);
    let upgrade_url = parsed
        .as_ref()
        .and_then(|v| v.get("upgrade_url"))
        .and_then(|s| s.as_str())
        .map(String::from);
    let contact_url = parsed
        .as_ref()
        .and_then(|v| v.get("contact_url"))
        .and_then(|s| s.as_str())
        .map(String::from);
    let limit = parsed.as_ref().and_then(|v| v.get("limit")).and_then(|l| {
        Some(RateLimitEndpoint {
            endpoint: l.get("endpoint")?.as_str()?.to_string(),
            requests_per_second: l
                .get("requests_per_second")
                .or_else(|| l.get("requestsPerSecond"))?
                .as_f64()?,
        })
    });

    Some(RateLimitDetail {
        retry_after,
        plan,
        limit,
        upgrade_url,
        contact_url,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client = ValyuClient::new("test-key");
        assert_eq!(client.api_key, "test-key");
        assert_eq!(client.base_url, API_BASE_URL);
        assert_eq!(
            client.max_rate_limit_retries,
            DEFAULT_MAX_RATE_LIMIT_RETRIES
        );
    }

    #[test]
    fn test_client_with_custom_url() {
        let client = ValyuClient::with_base_url("test-key", "https://custom.url/v1/");
        assert_eq!(client.api_key, "test-key");
        assert_eq!(client.base_url, "https://custom.url/v1");
    }
}
