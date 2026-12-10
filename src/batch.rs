//! Type definitions for the Valyu DeepResearch Batch API (`/v1/deepresearch/batches`).

use crate::types::{DeepResearchMode, DeepResearchSearchConfig, DeepResearchStatus};
use serde::{Deserialize, Serialize};

/// Status of a DeepResearch batch.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BatchStatus {
    /// Batch is open and accepting tasks.
    Open,
    /// Batch tasks are running.
    Processing,
    /// All tasks completed without errors.
    Completed,
    /// Batch finished, but one or more tasks failed.
    CompletedWithErrors,
    /// Batch was cancelled.
    Cancelled,
}

/// Task counts for a batch.
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct BatchCounts {
    /// Total tasks in the batch.
    #[serde(default)]
    pub total: i32,
    /// Queued tasks.
    #[serde(default)]
    pub queued: i32,
    /// Running tasks.
    #[serde(default)]
    pub running: i32,
    /// Completed tasks.
    #[serde(default)]
    pub completed: i32,
    /// Failed tasks.
    #[serde(default)]
    pub failed: i32,
    /// Cancelled tasks.
    #[serde(default)]
    pub cancelled: i32,
}

/// Full DeepResearch batch object.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DeepResearchBatch {
    /// Unique batch identifier.
    pub batch_id: String,
    /// Organization identifier.
    pub organisation_id: Option<String>,
    /// API key identifier.
    pub api_key_id: Option<String>,
    /// Credit account identifier.
    pub credit_id: Option<String>,
    /// Current batch status.
    pub status: BatchStatus,
    /// Research mode for tasks in this batch.
    pub mode: Option<DeepResearchMode>,
    /// Optional human-readable batch name.
    pub name: Option<String>,
    /// Output formats for tasks in this batch.
    pub output_formats: Option<Vec<serde_json::Value>>,
    /// Shared search configuration for tasks in this batch.
    pub search_params: Option<DeepResearchSearchConfig>,
    /// ISO 8601 creation timestamp.
    pub created_at: Option<String>,
    /// ISO 8601 completion timestamp.
    pub completed_at: Option<String>,
    /// Task counts by status.
    pub counts: Option<BatchCounts>,
    /// Total cost in dollars.
    pub cost: Option<f64>,
    /// Webhook secret (only returned once on creation).
    pub webhook_secret: Option<String>,
    /// Custom metadata.
    pub metadata: Option<serde_json::Value>,
}

/// Request body for creating a DeepResearch batch (`POST /v1/deepresearch/batches`).
#[derive(Debug, Clone, Serialize, Default)]
pub struct CreateBatchRequest {
    /// Optional name for the batch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// DeepResearch mode ("fast", "standard", "heavy", or "max"; not "instant").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<DeepResearchMode>,
    /// Output formats for tasks in this batch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_formats: Option<Vec<serde_json::Value>>,
    /// Search configuration shared by all tasks in the batch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<DeepResearchSearchConfig>,
    /// HTTPS webhook URL for batch completion notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// Custom metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

impl CreateBatchRequest {
    /// Create a new empty batch creation request.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the batch name.
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Set the DeepResearch mode.
    pub fn with_mode(mut self, mode: DeepResearchMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// Set output formats (e.g. `["markdown", "pdf"]`).
    pub fn with_output_formats(mut self, formats: Vec<String>) -> Self {
        self.output_formats = Some(formats.into_iter().map(serde_json::Value::String).collect());
        self
    }

    /// Set shared search configuration.
    pub fn with_search(mut self, search: DeepResearchSearchConfig) -> Self {
        self.search = Some(search);
        self
    }

    /// Set webhook URL.
    pub fn with_webhook_url(mut self, url: impl Into<String>) -> Self {
        self.webhook_url = Some(url.into());
        self
    }

    /// Set custom metadata.
    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = Some(metadata);
        self
    }
}

/// A single task to add to a DeepResearch batch (`POST /v1/deepresearch/batches/{id}/tasks`).
#[derive(Debug, Clone, Serialize)]
pub struct BatchTaskInput {
    /// Optional custom task identifier for tracking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Research query or task description.
    pub query: String,
    /// Natural language research strategy.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub research_strategy: Option<String>,
    /// Natural language report formatting instructions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_format: Option<String>,
    /// URLs to extract content from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub urls: Option<Vec<String>>,
    /// Custom metadata.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

impl BatchTaskInput {
    /// Create a new batch task input with a query.
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            id: None,
            query: query.into(),
            research_strategy: None,
            report_format: None,
            urls: None,
            metadata: None,
        }
    }

    /// Set a custom task tracking identifier.
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Set the research strategy.
    pub fn with_research_strategy(mut self, strategy: impl Into<String>) -> Self {
        self.research_strategy = Some(strategy.into());
        self
    }

    /// Set the report format instructions.
    pub fn with_report_format(mut self, report_format: impl Into<String>) -> Self {
        self.report_format = Some(report_format.into());
        self
    }

    /// Set URLs to extract content from.
    pub fn with_urls(mut self, urls: Vec<String>) -> Self {
        self.urls = Some(urls);
        self
    }

    /// Set custom metadata.
    pub fn with_metadata(mut self, metadata: serde_json::Value) -> Self {
        self.metadata = Some(metadata);
        self
    }
}

/// Response from creating a batch.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateBatchResponse {
    /// Whether creation succeeded.
    #[serde(default)]
    pub success: bool,
    /// Unique batch identifier.
    pub batch_id: Option<String>,
    /// Current batch status.
    pub status: Option<BatchStatus>,
    /// Mode used.
    pub mode: Option<DeepResearchMode>,
    /// Batch name.
    pub name: Option<String>,
    /// Output formats.
    pub output_formats: Option<Vec<serde_json::Value>>,
    /// Search params.
    pub search_params: Option<DeepResearchSearchConfig>,
    /// ISO 8601 creation timestamp.
    pub created_at: Option<String>,
    /// ISO 8601 completion timestamp.
    pub completed_at: Option<String>,
    /// Task counts.
    pub counts: Option<BatchCounts>,
    /// Cost in dollars.
    pub cost: Option<f64>,
    /// Webhook secret (only returned once).
    pub webhook_secret: Option<String>,
    /// Optional status message.
    pub message: Option<String>,
    /// Error message if failed.
    pub error: Option<String>,
}

/// Response from getting batch status (`GET /v1/deepresearch/batches/{id}`).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BatchStatusResponse {
    /// Whether the request succeeded.
    #[serde(default)]
    pub success: bool,
    /// Batch details.
    pub batch: Option<DeepResearchBatch>,
    /// Error message if failed.
    pub error: Option<String>,
}

/// Summary of a task created inside a batch.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BatchTaskCreated {
    /// Custom task ID, if supplied.
    pub task_id: Option<String>,
    /// DeepResearch task ID.
    pub deepresearch_id: String,
    /// Initial task status.
    pub status: String,
}

/// Response from adding tasks to a batch.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AddBatchTasksResponse {
    /// Whether the request succeeded.
    #[serde(default)]
    pub success: bool,
    /// Batch identifier.
    pub batch_id: Option<String>,
    /// Number of tasks added.
    pub added: Option<i32>,
    /// Created task summaries.
    pub tasks: Option<Vec<BatchTaskCreated>>,
    /// Updated batch counts.
    pub counts: Option<BatchCounts>,
    /// Optional status message.
    pub message: Option<String>,
    /// Error message if failed.
    pub error: Option<String>,
}

/// Item returned by `batch_list_tasks`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BatchTaskListItem {
    /// DeepResearch task identifier.
    pub deepresearch_id: String,
    /// Custom task identifier, if provided.
    pub task_id: Option<String>,
    /// Original query.
    pub query: String,
    /// Task status.
    pub status: DeepResearchStatus,
    /// ISO 8601 creation timestamp.
    pub created_at: String,
    /// ISO 8601 completion timestamp.
    pub completed_at: Option<String>,
    /// Output type (present when `include_output=true`).
    pub output_type: Option<String>,
    /// Task output (present when `include_output=true`).
    pub output: Option<serde_json::Value>,
    /// Sources (present when `include_output=true`).
    pub sources: Option<Vec<serde_json::Value>>,
    /// Images (present when `include_output=true`).
    pub images: Option<Vec<serde_json::Value>>,
    /// PDF URL (present when `include_output=true`).
    pub pdf_url: Option<String>,
    /// Deliverables (present when `include_output=true`).
    pub deliverables: Option<serde_json::Value>,
    /// Error message if failed.
    pub error: Option<String>,
    /// Cost in dollars.
    pub cost: Option<f64>,
}

/// Pagination metadata for batch task listing.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BatchPagination {
    /// Number of items returned in this page.
    pub count: i32,
    /// Cursor for the next page.
    pub last_key: Option<String>,
    /// Whether more pages exist.
    pub has_more: bool,
}

/// Query options for `batch_list_tasks`.
#[derive(Debug, Clone, Default)]
pub struct ListBatchTasksOptions {
    /// Filter by task status.
    pub status: Option<DeepResearchStatus>,
    /// Maximum number of tasks to return.
    pub limit: Option<u32>,
    /// Pagination cursor from a previous response.
    pub last_key: Option<String>,
    /// Include full output, sources, and images (default: false).
    pub include_output: Option<bool>,
}

/// Response from listing tasks in a batch.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ListBatchTasksResponse {
    /// Whether the request succeeded.
    #[serde(default)]
    pub success: bool,
    /// Batch identifier.
    pub batch_id: Option<String>,
    /// Tasks in this page.
    pub tasks: Option<Vec<BatchTaskListItem>>,
    /// Pagination metadata.
    pub pagination: Option<BatchPagination>,
    /// Error message if failed.
    pub error: Option<String>,
}

/// Response from cancelling a batch.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CancelBatchResponse {
    /// Whether cancellation succeeded.
    #[serde(default)]
    pub success: bool,
    /// Batch identifier.
    pub batch_id: Option<String>,
    /// Updated batch status ("cancelled").
    pub status: Option<BatchStatus>,
    /// Number of tasks cancelled.
    pub cancelled_count: Option<i32>,
    /// Optional status message.
    pub message: Option<String>,
    /// Error message if failed.
    pub error: Option<String>,
}

/// Response from listing batches (`GET /v1/deepresearch/batches`).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ListBatchesResponse {
    /// Whether the request succeeded.
    #[serde(default)]
    pub success: bool,
    /// List of batches.
    pub batches: Option<Vec<DeepResearchBatch>>,
    /// Error message if failed.
    pub error: Option<String>,
}

/// Options for polling a batch with `batch_wait`.
#[derive(Debug, Clone)]
pub struct BatchWaitOptions {
    /// Seconds between status polls (default: 10).
    pub poll_interval_secs: u64,
    /// Maximum seconds to wait before timing out (default: 7200).
    pub max_wait_secs: u64,
}

impl Default for BatchWaitOptions {
    fn default() -> Self {
        Self {
            poll_interval_secs: 10,
            max_wait_secs: 7200,
        }
    }
}
