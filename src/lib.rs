//! # Valyu Rust SDK
//!
//! Official Rust SDK for the [Valyu AI API](https://valyu.ai).
//!
//! Covers Search, Contents (sync & async jobs), Answer, DeepResearch (including HITL,
//! deliverables, tools, and workflows), Batch, Datasources, Workflows, Monitor, and
//! webhook signature verification.

#![warn(missing_docs)]
#![warn(clippy::all)]

#[macro_use]
mod string_enum;

/// DeepResearch Batch API types.
pub mod batch;
mod client;
/// Datasources API types.
pub mod datasources;
mod error;
/// Monitor API types.
pub mod monitor;
mod types;
/// Webhook signature verification helpers.
pub mod webhooks;
/// Workflows API types.
pub mod workflows;

// Re-export core client, errors, and webhook helpers
pub use client::ValyuClient;
pub use error::{
    FieldError, ProblemDetail, RateLimitDetail, RateLimitEndpoint, Result, ValyuError,
};
pub use webhooks::{
    verify_contents_webhook_signature, verify_monitor_webhook, verify_monitor_webhook_signature,
    verify_monitor_webhook_with_options, MonitorWebhookVerifyOptions,
};

// Re-export Search, Contents, Answer, and DeepResearch types
pub use types::{
    // Answer API
    AiUsage,
    // DeepResearch API
    AlertEmail,
    AlertEmailConfig,
    AnswerCost,
    AnswerRequest,
    AnswerResponse,
    AnswerSearchMetadata,
    AnswerSearchResult,
    // Contents API
    CacheState,
    ContentResult,
    ContentsAsyncJobResponse,
    ContentsJobResponse,
    ContentsJobStatus,
    ContentsJobWaitOptions,
    ContentsRequest,
    ContentsResponse,
    CoverArt,
    DeepResearchAssetResponse,
    DeepResearchCostDetail,
    DeepResearchCreateRequest,
    DeepResearchCreateResponse,
    DeepResearchFileAttachment,
    DeepResearchImage,
    DeepResearchListResponse,
    DeepResearchMCPServerConfig,
    DeepResearchMode,
    DeepResearchOperationResponse,
    DeepResearchProgress,
    DeepResearchRespondResponse,
    DeepResearchSearchConfig,
    DeepResearchSource,
    DeepResearchStatus,
    DeepResearchStatusResponse,
    DeepResearchTaskListItem,
    DeepResearchTogglePublicResponse,
    DeepResearchTools,
    DeepResearchUsage,
    // Search & Feedback API
    DeepSearchRequest,
    DeepSearchResponse,
    Deliverable,
    DeliverableInput,
    DeliverableResult,
    DeliverableStatus,
    DeliverableType,
    ExtractionMetadata,
    FeedbackRequest,
    FeedbackResponse,
    FeedbackSentiment,
    // Shared
    HistoricalCacheStrict,
    HitlConfig,
    Interaction,
    InteractionHistoryEntry,
    ResponseLength,
    ResponseWarning,
    ResultsBySource,
    SearchRequest,
    SearchResponse,
    SearchResult,
    SummaryOption,
    ToolConfig,
    ToolSetting,
    WorkflowRunInfo,
};

// Re-export Batch, Datasources, Workflows, and Monitor types
pub use batch::{
    AddBatchTasksResponse, BatchCounts, BatchPagination, BatchStatus, BatchStatusResponse,
    BatchTaskCreated, BatchTaskInput, BatchTaskListItem, BatchWaitOptions, CancelBatchResponse,
    CreateBatchRequest, CreateBatchResponse, DeepResearchBatch, ListBatchTasksOptions,
    ListBatchTasksResponse, ListBatchesResponse,
};
pub use datasources::{
    Datasource, DatasourceCategory, DatasourceCoverage, DatasourcePricing,
    DatasourcesCategoriesResponse, DatasourcesListResponse,
};
pub use monitor::{
    Monitor, MonitorAlert, MonitorAlertItem, MonitorAlertStatus, MonitorAlertsListOptions,
    MonitorAlertsListResponse, MonitorClinicalTrial, MonitorClinicalTrialChange,
    MonitorCreateRequest, MonitorDeepResearch, MonitorDeepResearchOptions, MonitorDeleteResponse,
    MonitorDigest, MonitorDigestEvery, MonitorExtract, MonitorFeedback,
    MonitorFeedbackDeleteResponse, MonitorFeedbackListResponse, MonitorFeedbackRequest,
    MonitorListOptions, MonitorListResponse, MonitorMode, MonitorPatent, MonitorPausedReason,
    MonitorPricing, MonitorUpdateRequest, MonitorWebhookEvent, MonitorWebhookTestResponse,
};
pub use workflows::{
    ResolvedWorkflowTemplate, Workflow, WorkflowCreateRequest, WorkflowDeleteResponse,
    WorkflowDeliverable, WorkflowPreviewRequest, WorkflowPreviewResponse, WorkflowTools,
    WorkflowUpdateRequest, WorkflowVariable, WorkflowVariableValidation, WorkflowVersionInput,
    WorkflowVersionSummary, WorkflowVersionsResponse, WorkflowsListOptions, WorkflowsListResponse,
};
