//! Type definitions for Valyu Search, Contents, Answer, and DeepResearch APIs.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A non-fatal notice attached by the API to search, answer, and DeepResearch responses
/// (for example, datasets skipped because the plan does not include them).
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct ResponseWarning {
    /// Machine-readable warning type (open set; new values may appear over time).
    #[serde(rename = "type")]
    pub warning_type: String,
    /// Human-readable description of the warning.
    pub message: String,
    /// Optional structured detail payload.
    pub detail: Option<serde_json::Value>,
}

/// Point-in-time strictness for `historical_cache` (backtest) requests.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum HistoricalCacheStrict {
    /// Disables the point-in-time guarantee.
    Off,
    /// Falls back to a live crawl so the query is not empty (API default).
    Prefer,
    /// Serves only content provably captured at or before `end_date`.
    Only,
}

// ========== Search API Types ==========

/// Request parameters for the Valyu Search API (`POST /v1/search`).
///
/// # Example
///
/// ```
/// use valyu::DeepSearchRequest;
///
/// let request = DeepSearchRequest::new("quantum computing")
///     .with_max_results(10)
///     .with_search_type("web")
///     .with_fast_mode(true);
/// ```
#[derive(Debug, Clone, Serialize)]
pub struct DeepSearchRequest {
    /// The search query text (required).
    pub query: String,

    /// Maximum number of results to return (1-20, default: 5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_num_results: Option<u8>,

    /// Type of search: "all", "web", "proprietary", or "news" (default: "all").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_type: Option<String>,

    /// Enable fast mode for reduced latency but shorter results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fast_mode: Option<bool>,

    /// Maximum cost per thousand retrievals in dollars.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_price: Option<f64>,

    /// Relevance threshold (0.0-1.0, default: 0.5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relevance_threshold: Option<f64>,

    /// Specific domains/URLs/datasets to search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub included_sources: Option<Vec<String>>,

    /// Sources to exclude from search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_sources: Option<Vec<String>>,

    /// Per-source ranking biases (source id -> bias weight).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_biases: Option<HashMap<String, f64>>,

    /// Natural language guide phrase for categorization.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,

    /// Response length: "short", "medium", "large", "max", or custom integer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_length: Option<ResponseLength>,

    /// 2-letter ISO country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,

    /// Whether this is a tool call (default: true).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_tool_call: Option<bool>,

    /// Start date for filtering results (YYYY-MM-DD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,

    /// End date for filtering results (YYYY-MM-DD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,

    /// When true with a date range, return the newest cached snapshot inside the range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub historical_cache: Option<bool>,

    /// Point-in-time strictness for `historical_cache` searches.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub historical_cache_strict: Option<HistoricalCacheStrict>,

    /// Search PubMed's complete abstract corpus instead of full-text papers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_abstracts: Option<bool>,

    /// When false, strips image URLs from markdown content while keeping alt text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_image_links: Option<bool>,

    /// Return URLs only without extracted content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url_only: Option<bool>,

    /// Natural language instructions to guide search ranking/filtering.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
}

/// Alias for [`DeepSearchRequest`] matching the `/v1/search` endpoint name.
pub type SearchRequest = DeepSearchRequest;

impl DeepSearchRequest {
    /// Create a new search request with just a query.
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            max_num_results: None,
            search_type: None,
            fast_mode: None,
            max_price: None,
            relevance_threshold: None,
            included_sources: None,
            excluded_sources: None,
            source_biases: None,
            category: None,
            response_length: None,
            country_code: None,
            is_tool_call: None,
            start_date: None,
            end_date: None,
            historical_cache: None,
            historical_cache_strict: None,
            include_abstracts: None,
            include_image_links: None,
            url_only: None,
            instructions: None,
        }
    }

    /// Set the maximum number of results (1-20).
    pub fn with_max_results(mut self, max: u8) -> Self {
        self.max_num_results = Some(max);
        self
    }

    /// Set the search type ("all", "web", "proprietary", or "news").
    pub fn with_search_type(mut self, search_type: impl Into<String>) -> Self {
        self.search_type = Some(search_type.into());
        self
    }

    /// Enable or disable fast mode.
    pub fn with_fast_mode(mut self, enabled: bool) -> Self {
        self.fast_mode = Some(enabled);
        self
    }

    /// Set the maximum price per thousand retrievals in dollars.
    pub fn with_max_price(mut self, price: f64) -> Self {
        self.max_price = Some(price);
        self
    }

    /// Set the relevance threshold (0.0-1.0).
    pub fn with_relevance_threshold(mut self, threshold: f64) -> Self {
        self.relevance_threshold = Some(threshold);
        self
    }

    /// Set the response length ("short", "medium", "large", or "max").
    pub fn with_response_length(mut self, length: impl Into<String>) -> Self {
        self.response_length = Some(ResponseLength::Preset(length.into()));
        self
    }

    /// Set a custom numeric response length in characters.
    pub fn with_custom_response_length(mut self, chars: i32) -> Self {
        self.response_length = Some(ResponseLength::Custom(chars));
        self
    }

    /// Set specific sources to include in the search.
    pub fn with_included_sources(mut self, sources: Vec<String>) -> Self {
        self.included_sources = Some(sources);
        self
    }

    /// Set specific sources to exclude from the search.
    pub fn with_excluded_sources(mut self, sources: Vec<String>) -> Self {
        self.excluded_sources = Some(sources);
        self
    }

    /// Set per-source ranking biases.
    pub fn with_source_biases(mut self, biases: HashMap<String, f64>) -> Self {
        self.source_biases = Some(biases);
        self
    }

    /// Set a natural language category guide phrase.
    pub fn with_category(mut self, category: impl Into<String>) -> Self {
        self.category = Some(category.into());
        self
    }

    /// Set the country code (2-letter ISO code).
    pub fn with_country_code(mut self, code: impl Into<String>) -> Self {
        self.country_code = Some(code.into());
        self
    }

    /// Set whether this is a tool call.
    pub fn with_is_tool_call(mut self, is_tool_call: bool) -> Self {
        self.is_tool_call = Some(is_tool_call);
        self
    }

    /// Set a date range for filtering results (YYYY-MM-DD format).
    pub fn with_date_range(mut self, start: impl Into<String>, end: impl Into<String>) -> Self {
        self.start_date = Some(start.into());
        self.end_date = Some(end.into());
        self
    }

    /// Enable or disable historical cache snapshots for date-bounded searches.
    pub fn with_historical_cache(mut self, enabled: bool) -> Self {
        self.historical_cache = Some(enabled);
        self
    }

    /// Set point-in-time strictness for historical cache searches.
    pub fn with_historical_cache_strict(mut self, strict: HistoricalCacheStrict) -> Self {
        self.historical_cache_strict = Some(strict);
        self
    }

    /// Enable searching PubMed's complete abstract corpus.
    pub fn with_include_abstracts(mut self, enabled: bool) -> Self {
        self.include_abstracts = Some(enabled);
        self
    }

    /// Control whether markdown image links are preserved in content.
    pub fn with_include_image_links(mut self, enabled: bool) -> Self {
        self.include_image_links = Some(enabled);
        self
    }

    /// Return URLs only without extracted content.
    pub fn with_url_only(mut self, enabled: bool) -> Self {
        self.url_only = Some(enabled);
        self
    }

    /// Set natural language search instructions.
    pub fn with_instructions(mut self, instructions: impl Into<String>) -> Self {
        self.instructions = Some(instructions.into());
        self
    }
}

/// Response from the Valyu Search API.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepSearchResponse {
    /// Whether the request was successful.
    pub success: bool,
    /// Error message if the request failed.
    pub error: Option<String>,
    /// Transaction ID for tracking.
    pub tx_id: Option<String>,
    /// The original query.
    pub query: Option<String>,
    /// Array of search results.
    pub results: Option<Vec<SearchResult>>,
    /// Breakdown of results by source type.
    pub results_by_source: Option<ResultsBySource>,
    /// Total deduction per thousand retrievals (legacy).
    pub total_deduction_pcm: Option<f64>,
    /// Total deduction in dollars.
    pub total_deduction_dollars: Option<f64>,
    /// Total number of characters in results.
    pub total_characters: Option<i64>,
    /// Non-fatal warnings from the API.
    pub warnings: Option<Vec<ResponseWarning>>,
}

/// Alias for [`DeepSearchResponse`].
pub type SearchResponse = DeepSearchResponse;

/// Individual search result from the Valyu API.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchResult {
    /// Unique identifier for the result.
    pub id: Option<String>,
    /// Title of the result.
    pub title: Option<String>,
    /// URL of the source.
    pub url: Option<String>,
    /// Content snippet, full text, or structured JSON value.
    pub content: Option<serde_json::Value>,
    /// Description/summary of the result.
    pub description: Option<String>,
    /// Source type (e.g., "web", "proprietary", dataset id).
    pub source: Option<String>,
    /// Source type detail (e.g., "website", "data", "forum").
    pub source_type: Option<String>,
    /// Data type ("structured" or "unstructured").
    pub data_type: Option<String>,
    /// Date string.
    pub date: Option<String>,
    /// Length of the content in characters.
    pub length: Option<i64>,
    /// Price/cost of this result.
    pub price: Option<f64>,
    /// URLs of associated images.
    pub image_url: Option<serde_json::Value>,
    /// Publication date (if available).
    pub publication_date: Option<String>,
    /// Paper abstract (when available).
    #[serde(rename = "abstract")]
    pub abstract_text: Option<String>,
    /// DOI (Digital Object Identifier) for academic papers.
    pub doi: Option<String>,
    /// Citation information.
    pub citation: Option<String>,
    /// Number of times this source has been cited.
    pub citation_count: Option<i32>,
    /// List of authors.
    pub authors: Option<Vec<String>>,
    /// References string.
    pub references: Option<String>,
    /// Relevance score (0.0-1.0).
    pub relevance_score: Option<f64>,
    /// Additional metadata.
    pub metadata: Option<serde_json::Value>,
}

/// Breakdown of results by source type.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ResultsBySource {
    /// Number of web results.
    pub web: Option<i32>,
    /// Number of proprietary/database results.
    pub proprietary: Option<i32>,
}

/// Sentiment values for search feedback (`POST /v1/feedback`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum FeedbackSentiment {
    /// Very positive feedback.
    #[serde(rename = "very good")]
    VeryGood,
    /// Positive feedback.
    #[serde(rename = "good")]
    Good,
    /// Negative feedback.
    #[serde(rename = "bad")]
    Bad,
    /// Very negative feedback.
    #[serde(rename = "very bad")]
    VeryBad,
}

/// Request body for `POST /v1/feedback`.
#[derive(Debug, Clone, Serialize)]
pub struct FeedbackRequest {
    /// Transaction ID of the search to rate.
    pub tx_id: String,
    /// Free-text feedback comment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback: Option<String>,
    /// Sentiment rating.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sentiment: Option<FeedbackSentiment>,
}

/// Response from `POST /v1/feedback`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FeedbackResponse {
    /// Whether the feedback submission succeeded.
    pub success: bool,
    /// Error message if the request failed.
    pub error: Option<String>,
}

// ========== Contents API Types ==========

/// Cache state reported on a extracted content item.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CacheState {
    /// Fresh cached copy.
    Hit,
    /// Crawled live for this request.
    Miss,
    /// Stale cached copy served while refreshing in the background.
    Stale,
}

/// Request parameters for the Valyu Contents API (`POST /v1/contents`).
#[derive(Debug, Clone, Serialize)]
pub struct ContentsRequest {
    /// Array of URLs to process (1-10 for sync; larger batches with `async: true`).
    pub urls: Vec<String>,

    /// Controls output size: "short", "medium", "large", "max", or custom integer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_length: Option<ResponseLength>,

    /// Extraction quality: "normal", "high", or "auto".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extract_effort: Option<String>,

    /// Summary instructions: boolean, custom string, or JSON schema.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<SummaryOption>,

    /// Maximum cost in dollars.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_price_dollars: Option<f64>,

    /// Capture screenshots of processed pages.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screenshot: Option<bool>,

    /// Process asynchronously as a background job (returns HTTP 202 with `job_id`).
    #[serde(skip_serializing_if = "Option::is_none", rename = "async")]
    pub is_async: Option<bool>,

    /// HTTPS webhook URL for async job completion notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,

    /// Start date for historical cache lookup (YYYY-MM-DD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,

    /// End date for historical cache lookup (YYYY-MM-DD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,

    /// Return the newest cached snapshot within the date range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub historical_cache: Option<bool>,

    /// Point-in-time strictness for `historical_cache`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub historical_cache_strict: Option<HistoricalCacheStrict>,

    /// When false, strips image URLs from markdown content while keeping alt text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_image_links: Option<bool>,

    /// Maximum acceptable cache age in seconds (0 forces a live crawl; max 2,592,000).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_age: Option<u32>,
}

/// Response length configuration for Search and Contents APIs.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum ResponseLength {
    /// Predefined size: "short", "medium", "large", or "max".
    Preset(String),
    /// Custom size in characters.
    Custom(i32),
}

/// Summary configuration for Contents API.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SummaryOption {
    /// Boolean flag for default summarization.
    Boolean(bool),
    /// Custom summarization instructions.
    Instructions(String),
    /// JSON schema for structured extraction.
    Schema(serde_json::Value),
}

impl ContentsRequest {
    /// Create a new Contents request with URLs.
    pub fn new(urls: Vec<String>) -> Self {
        Self {
            urls,
            response_length: None,
            extract_effort: None,
            summary: None,
            max_price_dollars: None,
            screenshot: None,
            is_async: None,
            webhook_url: None,
            start_date: None,
            end_date: None,
            historical_cache: None,
            historical_cache_strict: None,
            include_image_links: None,
            max_age: None,
        }
    }

    /// Set the response length preset ("short", "medium", "large", or "max").
    pub fn with_response_length(mut self, length: impl Into<String>) -> Self {
        self.response_length = Some(ResponseLength::Preset(length.into()));
        self
    }

    /// Set a custom response length in characters.
    pub fn with_custom_response_length(mut self, chars: i32) -> Self {
        self.response_length = Some(ResponseLength::Custom(chars));
        self
    }

    /// Set the extraction effort level ("normal", "high", or "auto").
    pub fn with_extract_effort(mut self, effort: impl Into<String>) -> Self {
        self.extract_effort = Some(effort.into());
        self
    }

    /// Enable or disable default summarization.
    pub fn with_summary(mut self, enabled: bool) -> Self {
        self.summary = Some(SummaryOption::Boolean(enabled));
        self
    }

    /// Set custom summarization instructions.
    pub fn with_summary_instructions(mut self, instructions: impl Into<String>) -> Self {
        self.summary = Some(SummaryOption::Instructions(instructions.into()));
        self
    }

    /// Set a JSON schema for structured extraction.
    pub fn with_summary_schema(mut self, schema: serde_json::Value) -> Self {
        self.summary = Some(SummaryOption::Schema(schema));
        self
    }

    /// Set the maximum price in dollars.
    pub fn with_max_price_dollars(mut self, max_price: f64) -> Self {
        self.max_price_dollars = Some(max_price);
        self
    }

    /// Enable or disable page screenshots.
    pub fn with_screenshot(mut self, enabled: bool) -> Self {
        self.screenshot = Some(enabled);
        self
    }

    /// Enable or disable asynchronous job processing.
    pub fn with_async(mut self, enabled: bool) -> Self {
        self.is_async = Some(enabled);
        self
    }

    /// Set a webhook URL for async job completion.
    pub fn with_webhook_url(mut self, url: impl Into<String>) -> Self {
        self.webhook_url = Some(url.into());
        self
    }

    /// Set date range for historical cache extraction (YYYY-MM-DD).
    pub fn with_date_range(mut self, start: impl Into<String>, end: impl Into<String>) -> Self {
        self.start_date = Some(start.into());
        self.end_date = Some(end.into());
        self
    }

    /// Enable or disable historical cache snapshots.
    pub fn with_historical_cache(mut self, enabled: bool) -> Self {
        self.historical_cache = Some(enabled);
        self
    }

    /// Set point-in-time strictness for historical cache extraction.
    pub fn with_historical_cache_strict(mut self, strict: HistoricalCacheStrict) -> Self {
        self.historical_cache_strict = Some(strict);
        self
    }

    /// Control whether markdown image links are kept in extracted content.
    pub fn with_include_image_links(mut self, enabled: bool) -> Self {
        self.include_image_links = Some(enabled);
        self
    }

    /// Set maximum acceptable cache age in seconds (0 forces live crawl).
    pub fn with_max_age(mut self, seconds: u32) -> Self {
        self.max_age = Some(seconds);
        self
    }
}

/// Response from the Valyu Contents API.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ContentsResponse {
    /// Whether the request was successful.
    pub success: bool,
    /// Error message if the request failed.
    pub error: Option<String>,
    /// Transaction ID for tracking.
    pub tx_id: Option<String>,
    /// Array of processed content results.
    pub results: Option<Vec<ContentResult>>,
    /// Number of URLs requested.
    pub urls_requested: Option<i32>,
    /// Number of URLs successfully processed.
    pub urls_processed: Option<i32>,
    /// Number of URLs that failed processing.
    pub urls_failed: Option<i32>,
    /// Total cost in dollars.
    pub total_cost_dollars: Option<f64>,
    /// Total number of characters in results.
    pub total_characters: Option<i64>,
    /// Whether extraction infrastructure is still provisioning.
    #[serde(rename = "isProvisioning")]
    pub is_provisioning: Option<bool>,
}

/// Individual content result from the Contents API.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ContentResult {
    /// Extraction status ("success", "failed", or "not_found").
    pub status: Option<String>,
    /// Error message when `status` is "failed" or "not_found".
    pub error: Option<String>,
    /// Title of the content.
    pub title: Option<String>,
    /// Source URL.
    pub url: Option<String>,
    /// Extracted content (markdown string, number, or structured JSON).
    pub content: Option<serde_json::Value>,
    /// Description/summary.
    pub description: Option<String>,
    /// AI summary (string or structured object).
    pub summary: Option<serde_json::Value>,
    /// Whether summarization succeeded.
    pub summary_success: Option<bool>,
    /// Content source identifier.
    pub source: Option<String>,
    /// Source type (e.g., "website").
    pub source_type: Option<String>,
    /// Data type ("structured" or "unstructured").
    pub data_type: Option<String>,
    /// Publication date.
    pub publication_date: Option<String>,
    /// Citation text.
    pub citation: Option<String>,
    /// Extracted images (legacy array format).
    pub images: Option<Vec<String>>,
    /// Image URLs map.
    pub image_url: Option<HashMap<String, String>>,
    /// Screenshot URL, if requested.
    pub screenshot_url: Option<String>,
    /// Cost for this URL (legacy field name).
    pub cost_dollars: Option<f64>,
    /// Price for this URL.
    pub price: Option<f64>,
    /// Number of characters (legacy field name).
    pub characters: Option<i64>,
    /// Content length in characters.
    pub length: Option<i64>,
    /// Cache state ("hit", "miss", or "stale").
    pub cache_state: Option<CacheState>,
    /// ISO 8601 capture timestamp of the page copy.
    pub crawled_at: Option<String>,
    /// HTTP status when the page returned 404 with a real body.
    pub http_status: Option<u16>,
    /// Final URL after redirects, when different from requested URL.
    pub final_url: Option<String>,
}

/// Status of an asynchronous Contents API job.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ContentsJobStatus {
    /// Queued and waiting to start.
    Pending,
    /// Currently extracting URLs.
    Processing,
    /// All URLs completed.
    Completed,
    /// Some URLs succeeded and some failed.
    Partial,
    /// Job failed.
    Failed,
}

/// Response from creating an asynchronous Contents job (`202 Accepted`).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ContentsAsyncJobResponse {
    /// Whether job creation succeeded.
    #[serde(default)]
    pub success: bool,
    /// Async job identifier.
    #[serde(alias = "jobId")]
    pub job_id: String,
    /// Initial job status ("pending").
    pub status: ContentsJobStatus,
    /// Total number of URLs queued.
    #[serde(alias = "urlsTotal", default)]
    pub urls_total: i32,
    /// Polling URL for this job.
    #[serde(alias = "pollUrl")]
    pub poll_url: Option<String>,
    /// Webhook signing secret (returned once when `webhook_url` is set).
    #[serde(alias = "webhookSecret")]
    pub webhook_secret: Option<String>,
    /// Transaction ID.
    #[serde(alias = "txId")]
    pub tx_id: Option<String>,
}

/// Status and results of an asynchronous Contents job (`GET /v1/contents/jobs/{job_id}`).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ContentsJobResponse {
    /// Whether the status check succeeded.
    #[serde(default)]
    pub success: bool,
    /// Async job identifier.
    #[serde(alias = "jobId", default)]
    pub job_id: String,
    /// Current job status.
    pub status: ContentsJobStatus,
    /// Total URLs in the job.
    #[serde(alias = "urlsTotal", default)]
    pub urls_total: i32,
    /// URLs processed so far.
    #[serde(alias = "urlsProcessed", default)]
    pub urls_processed: i32,
    /// URLs that failed.
    #[serde(alias = "urlsFailed", default)]
    pub urls_failed: i32,
    /// Job creation timestamp (epoch ms).
    #[serde(alias = "createdAt", default)]
    pub created_at: i64,
    /// Last update timestamp (epoch ms).
    #[serde(alias = "updatedAt", default)]
    pub updated_at: i64,
    /// Current batch index.
    #[serde(alias = "currentBatch")]
    pub current_batch: Option<i32>,
    /// Total batch count.
    #[serde(alias = "totalBatches")]
    pub total_batches: Option<i32>,
    /// Extracted content results (present once completed/partial).
    pub results: Option<Vec<ContentResult>>,
    /// Actual cost in dollars.
    #[serde(alias = "actualCostDollars")]
    pub actual_cost_dollars: Option<f64>,
    /// Error message if failed.
    pub error: Option<String>,
    /// Webhook signing secret, if present.
    #[serde(alias = "webhookSecret")]
    pub webhook_secret: Option<String>,
}

/// Options for polling an async Contents job with `wait_for_contents_job`.
#[derive(Debug, Clone)]
pub struct ContentsJobWaitOptions {
    /// Seconds between status polls (default: 5).
    pub poll_interval_secs: u64,
    /// Maximum seconds to wait before timing out (default: 600).
    pub max_wait_secs: u64,
}

impl Default for ContentsJobWaitOptions {
    fn default() -> Self {
        Self {
            poll_interval_secs: 5,
            max_wait_secs: 600,
        }
    }
}

// ========== Answer API Types ==========

/// Request parameters for the Valyu Answer API (`POST /v1/answer`).
#[derive(Debug, Clone, Serialize)]
pub struct AnswerRequest {
    /// The search query to process (required).
    pub query: String,
    /// Custom AI processing directives (max 2000 chars).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_instructions: Option<String>,
    /// JSON schema for structured responses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub structured_output: Option<serde_json::Value>,
    /// Type of search: "all", "web", "proprietary", or "news".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_type: Option<String>,
    /// Enable fast mode for reduced latency.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fast_mode: Option<bool>,
    /// Maximum CPM for search data.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data_max_price: Option<f64>,
    /// Specific domains/URLs/datasets to search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub included_sources: Option<Vec<String>>,
    /// Sources to exclude from search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_sources: Option<Vec<String>>,
    /// Start date for filtering results (YYYY-MM-DD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// End date for filtering results (YYYY-MM-DD).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// 2-letter ISO country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
}

impl AnswerRequest {
    /// Create a new Answer request with a query.
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            system_instructions: None,
            structured_output: None,
            search_type: None,
            fast_mode: None,
            data_max_price: None,
            included_sources: None,
            excluded_sources: None,
            start_date: None,
            end_date: None,
            country_code: None,
        }
    }

    /// Set custom system instructions for the AI.
    pub fn with_system_instructions(mut self, instructions: impl Into<String>) -> Self {
        self.system_instructions = Some(instructions.into());
        self
    }

    /// Set a JSON schema for structured output.
    pub fn with_structured_output(mut self, schema: serde_json::Value) -> Self {
        self.structured_output = Some(schema);
        self
    }

    /// Set the search type.
    pub fn with_search_type(mut self, search_type: impl Into<String>) -> Self {
        self.search_type = Some(search_type.into());
        self
    }

    /// Enable fast mode.
    pub fn with_fast_mode(mut self, enabled: bool) -> Self {
        self.fast_mode = Some(enabled);
        self
    }

    /// Set the maximum data price.
    pub fn with_data_max_price(mut self, price: f64) -> Self {
        self.data_max_price = Some(price);
        self
    }

    /// Set included sources.
    pub fn with_included_sources(mut self, sources: Vec<String>) -> Self {
        self.included_sources = Some(sources);
        self
    }

    /// Set excluded sources.
    pub fn with_excluded_sources(mut self, sources: Vec<String>) -> Self {
        self.excluded_sources = Some(sources);
        self
    }

    /// Set date range for filtering.
    pub fn with_date_range(mut self, start: impl Into<String>, end: impl Into<String>) -> Self {
        self.start_date = Some(start.into());
        self.end_date = Some(end.into());
        self
    }

    /// Set country code.
    pub fn with_country_code(mut self, code: impl Into<String>) -> Self {
        self.country_code = Some(code.into());
        self
    }
}

/// Extraction metadata attached to Answer responses when URLs were extracted.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExtractionMetadata {
    /// URLs requested for extraction.
    pub urls_requested: Option<i32>,
    /// URLs successfully extracted.
    pub urls_processed: Option<i32>,
    /// URLs that failed extraction.
    pub urls_failed: Option<i32>,
    /// Total characters extracted.
    pub total_characters: Option<i64>,
    /// Response length setting used.
    pub response_length: Option<String>,
    /// Extraction effort setting used.
    pub extract_effort: Option<String>,
}

/// Response from the Valyu Answer API.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AnswerResponse {
    /// Whether the request was successful.
    pub success: bool,
    /// Error message if the request failed.
    pub error: Option<String>,
    /// Transaction ID (current API field).
    pub tx_id: Option<String>,
    /// AI transaction ID (legacy field).
    pub ai_tx_id: Option<String>,
    /// The original query.
    pub original_query: Option<String>,
    /// AI-generated response (string or structured object).
    pub contents: Option<serde_json::Value>,
    /// Data type: "unstructured" or "structured".
    pub data_type: Option<String>,
    /// Sources used for the answer.
    pub search_results: Option<Vec<AnswerSearchResult>>,
    /// Search metadata.
    pub search_metadata: Option<AnswerSearchMetadata>,
    /// AI usage statistics.
    pub ai_usage: Option<AiUsage>,
    /// Cost breakdown.
    pub cost: Option<AnswerCost>,
    /// Extraction metadata, when applicable.
    pub extraction_metadata: Option<ExtractionMetadata>,
    /// Non-fatal warnings from the API.
    pub warnings: Option<Vec<ResponseWarning>>,
}

/// Search result included in Answer response.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AnswerSearchResult {
    /// Result title.
    pub title: Option<String>,
    /// Source URL.
    pub url: Option<String>,
    /// Content snippet (legacy field).
    pub snippet: Option<String>,
    /// Full or structured content.
    pub content: Option<serde_json::Value>,
    /// Description.
    pub description: Option<String>,
    /// Source identifier.
    pub source: Option<String>,
    /// Source type.
    pub source_type: Option<String>,
    /// Data type.
    pub data_type: Option<String>,
    /// Publication date.
    pub date: Option<String>,
    /// Content length.
    pub length: Option<i64>,
    /// Relevance score.
    pub relevance_score: Option<f64>,
    /// Associated image URLs.
    pub image_url: Option<serde_json::Value>,
    /// Paper abstract.
    #[serde(rename = "abstract")]
    pub abstract_text: Option<String>,
}

/// Search metadata for Answer API.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AnswerSearchMetadata {
    /// Search transaction ID (legacy).
    pub search_tx_id: Option<String>,
    /// Search transaction IDs (current).
    pub tx_ids: Option<Vec<String>>,
    /// Number of results found (legacy).
    pub result_count: Option<i32>,
    /// Number of results found (current).
    pub number_of_results: Option<i32>,
    /// Total characters retrieved.
    pub total_characters: Option<i64>,
}

/// AI usage statistics.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AiUsage {
    /// Input tokens used.
    pub input_tokens: Option<i64>,
    /// Output tokens generated.
    pub output_tokens: Option<i64>,
}

/// Cost breakdown for Answer API.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AnswerCost {
    /// Total cost in dollars (legacy field).
    pub total_dollars: Option<f64>,
    /// Search cost in dollars (legacy field).
    pub search_dollars: Option<f64>,
    /// AI processing cost in dollars (legacy field).
    pub ai_dollars: Option<f64>,
    /// Total deduction in dollars (current field).
    pub total_deduction_dollars: Option<f64>,
    /// Search deduction in dollars (current field).
    pub search_deduction_dollars: Option<f64>,
    /// Contents extraction deduction in dollars.
    pub contents_deduction_dollars: Option<f64>,
    /// AI processing deduction in dollars (current field).
    pub ai_deduction_dollars: Option<f64>,
}

// ========== DeepResearch API Types ==========

/// Research mode for DeepResearch API.
///
/// `Lite` is kept for backwards compatibility and serializes as `"standard"`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum DeepResearchMode {
    /// Instant mode - short cited answer in under ~30 seconds (no HITL, not for batches).
    Instant,
    /// Fast mode - quick lookups and simple questions.
    Fast,
    /// Standard mode - balanced research depth (default).
    #[default]
    Standard,
    /// Deprecated alias for [`DeepResearchMode::Standard`] (serializes as `"standard"`).
    #[serde(rename(serialize = "standard", deserialize = "lite"))]
    Lite,
    /// Heavy mode - comprehensive analysis.
    Heavy,
    /// Max mode - deepest research tier.
    Max,
}

/// Task status for DeepResearch.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeepResearchStatus {
    /// Task is waiting to start.
    Queued,
    /// Task is actively researching.
    Running,
    /// Task paused at a human-in-the-loop checkpoint waiting for input.
    AwaitingInput,
    /// Task is paused.
    Paused,
    /// Task completed successfully.
    Completed,
    /// Task failed.
    Failed,
    /// Task was cancelled.
    Cancelled,
}

/// File attachment for DeepResearch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeepResearchFileAttachment {
    /// Data URL or base64 content (e.g., `"data:application/pdf;base64,..."`).
    pub data: String,
    /// Original filename.
    pub filename: String,
    /// MIME type (e.g., `"application/pdf"`, `"image/png"`).
    #[serde(rename = "mediaType")]
    pub media_type: String,
    /// Optional context about this file (max 50,000 chars).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
}

/// Cover art for a DeepResearch PDF report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverArt {
    /// `"image"` (default) or `"pattern"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Base64 string or data URL of the picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// Public HTTPS URL of the picture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Optional filename.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filename: Option<String>,
    /// MIME type (`"image/png"` or `"image/jpeg"`).
    #[serde(skip_serializing_if = "Option::is_none", rename = "mediaType")]
    pub media_type: Option<String>,
}

/// MCP server configuration for DeepResearch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeepResearchMCPServerConfig {
    /// MCP server URL.
    pub url: String,
    /// Server name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Custom tool prefix.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_prefix: Option<String>,
    /// Authentication configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth: Option<serde_json::Value>,
    /// Allowed tools.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_tools: Option<Vec<String>>,
}

string_enum! {
    /// Deliverable file type.
    ///
    /// Unknown values from newer API versions deserialize as
    /// [`DeliverableType::Other`] and serialize back unchanged.
    pub enum DeliverableType {
        /// CSV file.
        Csv => "csv",
        /// Excel spreadsheet (XLSX).
        Xlsx => "xlsx",
        /// PowerPoint presentation (PPTX).
        Pptx => "pptx",
        /// Word document (DOCX).
        Docx => "docx",
        /// PDF document.
        Pdf => "pdf",
    }
}

string_enum! {
    /// Deliverable generation status.
    ///
    /// Unknown values from newer API versions deserialize as
    /// [`DeliverableStatus::Other`] and serialize back unchanged.
    pub enum DeliverableStatus {
        /// Generation is still in progress.
        Pending => "pending",
        /// Successfully generated.
        Completed => "completed",
        /// Generation failed (the report itself still completes).
        Failed => "failed",
    }
}

/// Structured deliverable specification for DeepResearch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deliverable {
    /// File type to generate.
    #[serde(rename = "type")]
    pub deliverable_type: DeliverableType,
    /// Description of what data to extract or content to generate (max 500 characters).
    pub description: String,
    /// Suggested column names (CSV/XLSX only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub columns: Option<Vec<String>>,
    /// Include column headers (CSV/XLSX, default: true).
    #[serde(skip_serializing_if = "Option::is_none", rename = "includeHeaders")]
    pub include_headers: Option<bool>,
    /// Sheet name (XLSX only).
    #[serde(skip_serializing_if = "Option::is_none", rename = "sheetName")]
    pub sheet_name: Option<String>,
    /// Number of slides to generate (PPTX only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slides: Option<u32>,
    /// Template name to use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
}

impl Deliverable {
    /// Create a structured deliverable of `deliverable_type` described by `description`.
    pub fn new(deliverable_type: DeliverableType, description: impl Into<String>) -> Self {
        Self {
            deliverable_type,
            description: description.into(),
            columns: None,
            include_headers: None,
            sheet_name: None,
            slides: None,
            template: None,
        }
    }

    /// Set suggested column names (CSV/XLSX).
    pub fn with_columns<I, S>(mut self, columns: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.columns = Some(columns.into_iter().map(Into::into).collect());
        self
    }

    /// Include or omit column headers (CSV/XLSX).
    pub fn with_include_headers(mut self, include: bool) -> Self {
        self.include_headers = Some(include);
        self
    }

    /// Set the sheet name (XLSX).
    pub fn with_sheet_name(mut self, name: impl Into<String>) -> Self {
        self.sheet_name = Some(name.into());
        self
    }

    /// Set the number of slides (PPTX).
    pub fn with_slides(mut self, slides: u32) -> Self {
        self.slides = Some(slides);
        self
    }

    /// Set the template name.
    pub fn with_template(mut self, template: impl Into<String>) -> Self {
        self.template = Some(template.into());
        self
    }
}

/// One entry of [`DeepResearchCreateRequest::deliverables`].
///
/// Usually built through `From`: a `&str`/`String` becomes [`DeliverableInput::Text`],
/// a [`Deliverable`] becomes [`DeliverableInput::Structured`], and a
/// `serde_json::Value` (the 0.3.x form) becomes [`DeliverableInput::Raw`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum DeliverableInput {
    /// A file type or free-text description (e.g. `"xlsx"`).
    Text(String),
    /// Structured deliverable specification.
    Structured(Deliverable),
    /// Any other JSON value, sent as-is.
    Raw(serde_json::Value),
}

impl From<&str> for DeliverableInput {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string())
    }
}

impl From<String> for DeliverableInput {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<DeliverableType> for DeliverableInput {
    fn from(value: DeliverableType) -> Self {
        Self::Text(value.as_str().to_string())
    }
}

impl From<Deliverable> for DeliverableInput {
    fn from(value: Deliverable) -> Self {
        Self::Structured(value)
    }
}

impl From<serde_json::Value> for DeliverableInput {
    fn from(value: serde_json::Value) -> Self {
        match value {
            serde_json::Value::String(text) => Self::Text(text),
            other => Self::Raw(other),
        }
    }
}

/// Generated deliverable result in a DeepResearch status response.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeliverableResult {
    /// Unique deliverable ID.
    pub id: String,
    /// Original request description.
    #[serde(default)]
    pub request: String,
    /// File type (`"csv"`, `"xlsx"`, `"pptx"`, `"docx"`, `"pdf"`).
    #[serde(rename = "type")]
    pub deliverable_type: String,
    /// Generation status.
    pub status: DeliverableStatus,
    /// Generated filename or title.
    #[serde(default)]
    pub title: String,
    /// Deliverable content description.
    pub description: Option<String>,
    /// Authenticated URL to download the file.
    #[serde(default)]
    pub url: String,
    /// Storage key of the generated file (empty when the API does not send it).
    #[serde(default)]
    pub s3_key: String,
    /// Number of rows (CSV/XLSX).
    pub row_count: Option<i64>,
    /// Number of columns (CSV/XLSX).
    pub column_count: Option<i64>,
    /// Error message when `status` is [`DeliverableStatus::Failed`].
    pub error: Option<String>,
    /// Unix timestamp of creation.
    pub created_at: Option<i64>,
}

/// Per-tool configuration with optional call cap.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ToolConfig {
    /// Enable or disable this tool.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Maximum tool calls allowed (0 disables the tool).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_calls: Option<u32>,
}

/// Tool toggle: either a simple boolean or a [`ToolConfig`].
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ToolSetting {
    /// Simple enable/disable flag.
    Enabled(bool),
    /// Detailed configuration with optional call cap.
    Config(ToolConfig),
}

/// Tools configuration for DeepResearch tasks.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeepResearchTools {
    /// Code execution sandbox.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_execution: Option<ToolSetting>,
    /// Page screenshot capture.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screenshots: Option<ToolSetting>,
    /// Headless browser interaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub browser_use: Option<ToolSetting>,
    /// Chart/graph generation embedded in the report.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charts: Option<ToolSetting>,
}

/// Alert email notification config for DeepResearch completion.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AlertEmail {
    /// Plain email address.
    Email(String),
    /// Email with a custom report URL template (must include `{id}`).
    Config(AlertEmailConfig),
}

/// Structured alert email configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertEmailConfig {
    /// Recipient email address.
    pub email: String,
    /// Optional custom URL containing `{id}` placeholder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_url: Option<String>,
}

/// Human-in-the-loop (HITL) checkpoint configuration.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HitlConfig {
    /// Pause before research to ask clarifying questions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planning_questions: Option<bool>,
    /// Pause after planning for user to review the research plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_review: Option<bool>,
    /// Pause after research to filter sources by domain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_review: Option<bool>,
    /// Pause after source review to review the report outline.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outline_review: Option<bool>,
}

/// Active HITL interaction checkpoint on a paused/awaiting_input task.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Interaction {
    /// Interaction ID to pass to `deepresearch_respond`.
    pub interaction_id: String,
    /// Checkpoint type (`"planning_questions"`, `"plan_review"`, `"source_review"`, `"outline_review"`).
    #[serde(rename = "type")]
    pub interaction_type: String,
    /// Checkpoint-specific payload.
    pub data: serde_json::Value,
    /// Unix timestamp in milliseconds when the checkpoint fired.
    pub created_at: i64,
    /// Timeout duration in milliseconds.
    pub timeout_ms: i64,
    /// Optional schema hint for the expected response shape.
    pub expected_response: Option<serde_json::Value>,
}

/// History entry for a completed or timed-out HITL checkpoint.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct InteractionHistoryEntry {
    /// Interaction identifier.
    pub interaction_id: String,
    /// Checkpoint type.
    #[serde(rename = "type")]
    pub interaction_type: String,
    /// Unix timestamp in milliseconds when the checkpoint fired.
    pub created_at: i64,
    /// Unix timestamp in milliseconds when the user responded.
    pub responded_at: Option<i64>,
    /// True if the checkpoint timed out and auto-continued.
    pub auto_continued: bool,
    /// The user's response payload, if provided.
    pub response: Option<serde_json::Value>,
}

/// Search configuration for DeepResearch and Batch tasks.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DeepResearchSearchConfig {
    /// Type of search: "all", "web", or "proprietary".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_type: Option<String>,
    /// Sources to include in search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub included_sources: Option<Vec<String>>,
    /// Sources to exclude from search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded_sources: Option<Vec<String>>,
    /// Per-source ranking biases.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_biases: Option<HashMap<String, f64>>,
    /// Inclusive start date (YYYY-MM-DD or ISO-8601 datetime with `historical_cache`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Inclusive end date (YYYY-MM-DD or ISO-8601 datetime with `historical_cache`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Return newest cached snapshot inside the date range.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub historical_cache: Option<bool>,
    /// Point-in-time strictness for `historical_cache`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub historical_cache_strict: Option<HistoricalCacheStrict>,
    /// Category filter for search results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// 2-letter ISO country code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_code: Option<String>,
}

/// Request parameters for creating a DeepResearch task (`POST /v1/deepresearch/tasks`).
#[derive(Debug, Clone, Serialize)]
pub struct DeepResearchCreateRequest {
    /// Research query or task description (required unless `workflow_id` is set).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,

    /// Research mode: "instant", "fast", "standard", "heavy", or "max".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<DeepResearchMode>,

    /// Output formats: e.g. `["markdown"]`, `["markdown", "pdf"]`, `"toon"`, or a JSON schema.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_formats: Option<Vec<serde_json::Value>>,

    /// Skills to enable for this task (e.g. `["forecasting"]`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skills: Option<Vec<String>>,

    /// Legacy natural language strategy instructions (prefer `research_strategy`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strategy: Option<String>,

    /// Natural language strategy to guide the research phase.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub research_strategy: Option<String>,

    /// Natural language instructions for output format (highest priority).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_format: Option<String>,

    /// Search configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<DeepResearchSearchConfig>,

    /// URLs to extract content from (max 10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub urls: Option<Vec<String>>,

    /// File attachments (max 10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<DeepResearchFileAttachment>>,

    /// Deliverables to generate (CSV, XLSX, PPTX, DOCX, PDF).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deliverables: Option<Vec<DeliverableInput>>,

    /// MCP server configurations (max 5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mcp_servers: Option<Vec<DeepResearchMCPServerConfig>>,

    /// Deprecated: prefer `tools.code_execution`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_execution: Option<bool>,

    /// Granular tools configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<DeepResearchTools>,

    /// Previous DeepResearch IDs to use as context (max 3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_reports: Option<Vec<String>>,

    /// HTTPS URL for completion notification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,

    /// Email notification on completion.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alert_email: Option<AlertEmail>,

    /// Brand collection (kit) ID (`"none"` opts out of org default).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub brand_collection_id: Option<String>,

    /// Cover art for this report's PDF.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_art: Option<CoverArt>,

    /// Custom metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,

    /// Human-in-the-loop checkpoint configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hitl: Option<HitlConfig>,

    /// Workflow slug to run (mutually exclusive with `query`/`research_strategy`/`report_format`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow_id: Option<String>,

    /// Variable values for the workflow template.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow_params: Option<serde_json::Value>,

    /// Specific workflow version to run (defaults to current).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow_version: Option<u32>,
}

impl DeepResearchCreateRequest {
    /// Create a new DeepResearch request with a query.
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: Some(query.into()),
            mode: None,
            output_formats: None,
            skills: None,
            strategy: None,
            research_strategy: None,
            report_format: None,
            search: None,
            urls: None,
            files: None,
            deliverables: None,
            mcp_servers: None,
            code_execution: None,
            tools: None,
            previous_reports: None,
            webhook_url: None,
            alert_email: None,
            brand_collection_id: None,
            cover_art: None,
            metadata: None,
            hitl: None,
            workflow_id: None,
            workflow_params: None,
            workflow_version: None,
        }
    }

    /// Create a DeepResearch request backed by a workflow template.
    pub fn from_workflow(workflow_id: impl Into<String>) -> Self {
        Self {
            query: None,
            mode: None,
            output_formats: None,
            skills: None,
            strategy: None,
            research_strategy: None,
            report_format: None,
            search: None,
            urls: None,
            files: None,
            deliverables: None,
            mcp_servers: None,
            code_execution: None,
            tools: None,
            previous_reports: None,
            webhook_url: None,
            alert_email: None,
            brand_collection_id: None,
            cover_art: None,
            metadata: None,
            hitl: None,
            workflow_id: Some(workflow_id.into()),
            workflow_params: None,
            workflow_version: None,
        }
    }

    /// Set the research mode.
    pub fn with_mode(mut self, mode: DeepResearchMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// Set output formats (e.g., `["markdown", "pdf"]`).
    pub fn with_output_formats(mut self, formats: Vec<String>) -> Self {
        self.output_formats = Some(formats.into_iter().map(serde_json::Value::String).collect());
        self
    }

    /// Set a JSON schema for structured output.
    pub fn with_structured_output(mut self, schema: serde_json::Value) -> Self {
        self.output_formats = Some(vec![schema]);
        self
    }

    /// Set skills to enable for this task.
    pub fn with_skills(mut self, skills: Vec<String>) -> Self {
        self.skills = Some(skills);
        self
    }

    /// Set natural language strategy instructions (sets `research_strategy`).
    pub fn with_strategy(mut self, strategy: impl Into<String>) -> Self {
        self.research_strategy = Some(strategy.into());
        self
    }

    /// Set natural language research strategy instructions.
    pub fn with_research_strategy(mut self, strategy: impl Into<String>) -> Self {
        self.research_strategy = Some(strategy.into());
        self
    }

    /// Set natural language report formatting instructions.
    pub fn with_report_format(mut self, report_format: impl Into<String>) -> Self {
        self.report_format = Some(report_format.into());
        self
    }

    /// Set search configuration.
    pub fn with_search(mut self, search: DeepResearchSearchConfig) -> Self {
        self.search = Some(search);
        self
    }

    /// Set URLs to extract content from.
    pub fn with_urls(mut self, urls: Vec<String>) -> Self {
        self.urls = Some(urls);
        self
    }

    /// Set file attachments.
    pub fn with_files(mut self, files: Vec<DeepResearchFileAttachment>) -> Self {
        self.files = Some(files);
        self
    }

    /// Set deliverables to generate (max 10).
    ///
    /// Accepts anything convertible into [`DeliverableInput`]: file type strings,
    /// [`DeliverableType`]s, structured [`Deliverable`]s, or `serde_json::Value`s.
    ///
    /// ```
    /// use valyu::{DeepResearchCreateRequest, Deliverable, DeliverableInput, DeliverableType};
    ///
    /// let request = DeepResearchCreateRequest::new("Market research").with_deliverables([
    ///     DeliverableInput::from("xlsx"),
    ///     Deliverable::new(DeliverableType::Pptx, "10-slide summary").with_slides(10).into(),
    /// ]);
    /// assert_eq!(request.deliverables.as_ref().map(Vec::len), Some(2));
    /// ```
    pub fn with_deliverables<I>(mut self, deliverables: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<DeliverableInput>,
    {
        self.deliverables = Some(deliverables.into_iter().map(Into::into).collect());
        self
    }

    /// Set MCP server configurations.
    pub fn with_mcp_servers(mut self, servers: Vec<DeepResearchMCPServerConfig>) -> Self {
        self.mcp_servers = Some(servers);
        self
    }

    /// Enable or disable code execution.
    pub fn with_code_execution(mut self, enabled: bool) -> Self {
        self.code_execution = Some(enabled);
        self
    }

    /// Set granular tools configuration.
    pub fn with_tools(mut self, tools: DeepResearchTools) -> Self {
        self.tools = Some(tools);
        self
    }

    /// Set previous report IDs for context.
    pub fn with_previous_reports(mut self, report_ids: Vec<String>) -> Self {
        self.previous_reports = Some(report_ids);
        self
    }

    /// Set webhook URL for completion notification.
    pub fn with_webhook_url(mut self, url: impl Into<String>) -> Self {
        self.webhook_url = Some(url.into());
        self
    }

    /// Set completion alert email.
    pub fn with_alert_email(mut self, alert_email: AlertEmail) -> Self {
        self.alert_email = Some(alert_email);
        self
    }

    /// Set brand collection (kit) ID.
    pub fn with_brand_collection_id(mut self, id: impl Into<String>) -> Self {
        self.brand_collection_id = Some(id.into());
        self
    }

    /// Set cover art for the generated PDF report.
    pub fn with_cover_art(mut self, cover_art: CoverArt) -> Self {
        self.cover_art = Some(cover_art);
        self
    }

    /// Set custom metadata.
    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = Some(metadata);
        self
    }

    /// Set human-in-the-loop checkpoint configuration.
    pub fn with_hitl(mut self, hitl: HitlConfig) -> Self {
        self.hitl = Some(hitl);
        self
    }

    /// Set workflow parameters when running a workflow.
    pub fn with_workflow_params(mut self, params: serde_json::Value) -> Self {
        self.workflow_params = Some(params);
        self
    }

    /// Set specific workflow version when running a workflow.
    pub fn with_workflow_version(mut self, version: u32) -> Self {
        self.workflow_version = Some(version);
        self
    }
}

/// Workflow metadata attached to a DeepResearch task created from a workflow.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WorkflowRunInfo {
    /// Workflow slug.
    pub slug: Option<String>,
    /// Workflow version number.
    pub version: Option<u32>,
}

/// Response from creating a DeepResearch task.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepResearchCreateResponse {
    /// Whether the request was successful.
    #[serde(default)]
    pub success: bool,
    /// Unique task identifier.
    pub deepresearch_id: Option<String>,
    /// Current task status.
    pub status: Option<DeepResearchStatus>,
    /// Research mode used.
    pub mode: Option<DeepResearchMode>,
    /// Deprecated mode field kept for backward compatibility.
    pub model: Option<DeepResearchMode>,
    /// Mode as reported by the API (set for instant tasks).
    pub research_mode: Option<DeepResearchMode>,
    /// Task creation timestamp.
    pub created_at: Option<serde_json::Value>,
    /// Custom metadata.
    pub metadata: Option<serde_json::Value>,
    /// Whether the task is publicly accessible.
    pub public: Option<bool>,
    /// Webhook secret for signature verification (only returned once).
    pub webhook_secret: Option<String>,
    /// Additional status message.
    pub message: Option<String>,
    /// Workflow run info if created from a workflow.
    pub workflow: Option<WorkflowRunInfo>,
    /// Non-fatal warnings from the API.
    pub warnings: Option<Vec<ResponseWarning>>,
    /// Error message if failed.
    pub error: Option<String>,
}

/// Progress information for a running task.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepResearchProgress {
    /// Current step number.
    pub current_step: i32,
    /// Total number of steps.
    pub total_steps: i32,
}

/// Source information from research.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepResearchSource {
    /// Source title.
    pub title: String,
    /// Source URL.
    pub url: String,
    /// Content snippet.
    pub snippet: Option<String>,
    /// Description.
    pub description: Option<String>,
    /// Source type (web, pubmed, etc.).
    pub source: Option<String>,
    /// Organization ID.
    pub org_id: Option<String>,
    /// Price/cost.
    pub price: Option<f64>,
    /// Document ID.
    pub id: Option<String>,
    /// Numeric document ID.
    pub doc_id: Option<i64>,
    /// DOI for academic papers.
    pub doi: Option<String>,
    /// Document category.
    pub category: Option<String>,
    /// Numeric source ID.
    pub source_id: Option<i64>,
    /// Word count.
    pub word_count: Option<i32>,
    /// Text fragment.
    pub fragment: Option<String>,
}

/// Image metadata from research (chart, AI-generated, or screenshot).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepResearchImage {
    /// Unique image identifier.
    pub image_id: String,
    /// Image type: "chart", "ai_generated", or "screenshot".
    pub image_type: String,
    /// Associated DeepResearch ID (when included).
    pub deepresearch_id: Option<String>,
    /// Image title.
    pub title: Option<String>,
    /// Image description.
    pub description: Option<String>,
    /// Image URL.
    pub image_url: String,
    /// S3 key (when included).
    pub s3_key: Option<String>,
    /// Creation timestamp (epoch ms).
    pub created_at: Option<i64>,
    /// Chart type (e.g., "line", "bar", "stackedBar").
    pub chart_type: Option<String>,
    /// Chart kind.
    pub chart_kind: Option<String>,
    /// X-axis label for charts.
    pub x_axis_label: Option<String>,
    /// Y-axis label for charts.
    pub y_axis_label: Option<String>,
    /// Structured chart data series.
    pub data_series: Option<Vec<serde_json::Value>>,
    /// Source URL (for screenshots).
    pub source_url: Option<String>,
    /// Capture timestamp (for screenshots).
    pub captured_at: Option<i64>,
}

/// Usage and cost breakdown.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepResearchUsage {
    /// Search cost in dollars.
    pub search_cost: f64,
    /// Contents extraction cost in dollars.
    pub contents_cost: f64,
    /// AI processing cost in dollars.
    pub ai_cost: f64,
    /// Compute cost in dollars.
    pub compute_cost: f64,
    /// Total cost in dollars.
    pub total_cost: f64,
}

/// Line-by-line cost detail for a DeepResearch task.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepResearchCostDetail {
    /// Base task cost in USD.
    pub base_usd: Option<f64>,
    /// Per-tool cost items.
    #[serde(default)]
    pub tools: Vec<serde_json::Value>,
    /// Per-dataset cost items.
    #[serde(default)]
    pub datasets: Vec<serde_json::Value>,
    /// Total cost in USD.
    pub total_usd: Option<f64>,
    /// Base cost in credits.
    pub base_credits: Option<f64>,
    /// Total cost in credits.
    pub total_credits: Option<f64>,
}

/// Response from getting task status (`GET /v1/deepresearch/tasks/{id}/status`).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepResearchStatusResponse {
    /// Whether the request was successful.
    #[serde(default)]
    pub success: bool,
    /// Unique task identifier.
    pub deepresearch_id: Option<String>,
    /// Current task status.
    pub status: Option<DeepResearchStatus>,
    /// Original research query.
    pub query: Option<String>,
    /// Research mode used.
    pub mode: Option<DeepResearchMode>,
    /// Mode as reported by the API (set for instant tasks).
    pub research_mode: Option<DeepResearchMode>,
    /// Requested output formats.
    pub output_formats: Option<Vec<serde_json::Value>>,
    /// Output formats as reported by the API.
    pub research_output_formats: Option<Vec<serde_json::Value>>,
    /// Task creation timestamp (ISO string or Unix timestamp).
    pub created_at: Option<serde_json::Value>,
    /// Whether the task is publicly accessible.
    pub public: Option<bool>,
    /// Progress information (when running).
    pub progress: Option<DeepResearchProgress>,
    /// Conversation messages.
    pub messages: Option<Vec<serde_json::Value>>,
    /// Completion timestamp (ISO string or Unix timestamp).
    pub completed_at: Option<serde_json::Value>,
    /// Research output (markdown string or JSON object).
    pub output: Option<serde_json::Value>,
    /// Output type: "markdown", "json", or "toon".
    pub output_type: Option<String>,
    /// Auto-generated report title.
    pub title: Option<String>,
    /// Total word count of the synthesized report.
    pub total_word_count: Option<i64>,
    /// PDF download URL (if requested).
    pub pdf_url: Option<String>,
    /// Generated images.
    pub images: Option<Vec<DeepResearchImage>>,
    /// Completed deliverables.
    pub deliverables: Option<Vec<DeliverableResult>>,
    /// Deliverables still pending generation.
    pub pending_deliverables: Option<Vec<DeliverableResult>>,
    /// Sources used in research.
    pub sources: Option<Vec<DeepResearchSource>>,
    /// Total cost in dollars.
    pub cost: Option<f64>,
    /// Total cost in platform credits.
    pub cost_credits: Option<f64>,
    /// Detailed cost breakdown (legacy).
    pub usage: Option<DeepResearchUsage>,
    /// Itemized cost breakdown in USD.
    pub cost_breakdown: Option<serde_json::Value>,
    /// Itemized cost breakdown in credits.
    pub cost_breakdown_credits: Option<serde_json::Value>,
    /// Line-by-line cost detail.
    pub cost_detail: Option<DeepResearchCostDetail>,
    /// Resolved tools configuration.
    pub tools: Option<DeepResearchTools>,
    /// Batch ID if task belongs to a batch.
    pub batch_id: Option<String>,
    /// Batch task ID if task belongs to a batch.
    pub batch_task_id: Option<String>,
    /// Resolved HITL configuration.
    pub hitl_config: Option<HashMap<String, bool>>,
    /// Active HITL checkpoint (present when `awaiting_input` or `paused`).
    pub interaction: Option<Interaction>,
    /// History of completed/timed-out HITL checkpoints.
    pub hitl_history: Option<Vec<InteractionHistoryEntry>>,
    /// Non-fatal warnings from the API.
    pub warnings: Option<Vec<ResponseWarning>>,
    /// Error message if failed.
    pub error: Option<String>,
    /// Machine-readable error code.
    pub error_code: Option<String>,
}

/// Response from listing tasks (`GET /v1/deepresearch/list`).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepResearchListResponse {
    /// Whether the request was successful.
    #[serde(default)]
    pub success: bool,
    /// List of tasks.
    pub data: Option<Vec<DeepResearchTaskListItem>>,
    /// Error message if failed.
    pub error: Option<String>,
}

/// Minimal task info for list view.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepResearchTaskListItem {
    /// Unique task identifier.
    pub deepresearch_id: String,
    /// Research query.
    pub query: String,
    /// Auto-generated report title.
    pub title: Option<String>,
    /// Current status.
    pub status: DeepResearchStatus,
    /// Creation timestamp.
    pub created_at: serde_json::Value,
    /// Whether publicly accessible.
    pub public: Option<bool>,
}

/// Response from update/cancel/delete operations.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepResearchOperationResponse {
    /// Whether the request was successful.
    #[serde(default)]
    pub success: bool,
    /// Status message.
    pub message: Option<String>,
    /// Task identifier.
    pub deepresearch_id: Option<String>,
    /// Error message if failed.
    pub error: Option<String>,
}

/// Response from toggling task public visibility (`POST /v1/deepresearch/tasks/{id}/public`).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepResearchTogglePublicResponse {
    /// Whether the request succeeded.
    #[serde(default)]
    pub success: bool,
    /// Status message.
    pub message: Option<String>,
    /// Task identifier.
    pub deepresearch_id: Option<String>,
    /// Updated public visibility flag.
    pub public: Option<bool>,
    /// Error message if failed.
    pub error: Option<String>,
}

/// Binary asset response from `GET /v1/deepresearch/tasks/{id}/assets/{asset_id}`.
#[derive(Debug, Clone)]
pub struct DeepResearchAssetResponse {
    /// Raw binary asset bytes.
    pub data: Vec<u8>,
    /// MIME type from `Content-Type` header.
    pub content_type: String,
}

/// Response from answering a HITL checkpoint (`POST /v1/deepresearch/tasks/{id}/respond`).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepResearchRespondResponse {
    /// Whether the response was accepted.
    #[serde(default)]
    pub success: bool,
    /// Updated task status.
    pub status: Option<String>,
    /// Task identifier.
    pub deepresearch_id: Option<String>,
    /// Error message if failed.
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_builder() {
        let request = DeepSearchRequest::new("quantum computing")
            .with_max_results(10)
            .with_search_type("web")
            .with_fast_mode(true)
            .with_instructions("focus on recent papers");

        assert_eq!(request.query, "quantum computing");
        assert_eq!(request.max_num_results, Some(10));
        assert_eq!(request.search_type, Some("web".to_string()));
        assert_eq!(request.fast_mode, Some(true));
        assert_eq!(
            request.instructions,
            Some("focus on recent papers".to_string())
        );
    }

    #[test]
    fn test_request_serialization() {
        let request = DeepSearchRequest::new("test query").with_max_results(5);

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("test query"));
        assert!(json.contains("max_num_results"));
    }

    #[test]
    fn test_deepresearch_lite_serializes_as_standard() {
        let req = DeepResearchCreateRequest::new("test").with_mode(DeepResearchMode::Lite);
        let json = serde_json::to_value(&req).unwrap();
        assert_eq!(json["mode"], "standard");
        assert_eq!(json["query"], "test");
    }
}
