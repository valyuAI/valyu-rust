//! Type definitions for the Valyu Workflows API (`/v1/workflows`).

use serde::{Deserialize, Serialize};

/// Validation rules for a workflow template variable.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkflowVariableValidation {
    /// Minimum string length.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_length: Option<usize>,
    /// Maximum string length.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_length: Option<usize>,
    /// Regex pattern.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    /// Allowed values for `enum` variables.
    #[serde(skip_serializing_if = "Option::is_none", rename = "enum")]
    pub enum_values: Option<Vec<String>>,
}

/// Variable placeholder declared by a workflow template.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowVariable {
    /// Variable key referenced as `{key}` in the template.
    pub key: String,
    /// Human-readable label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Variable input type (`"text"`, `"textarea"`, `"number"`, `"date"`, `"enum"`).
    #[serde(skip_serializing_if = "Option::is_none", rename = "type")]
    pub var_type: Option<String>,
    /// Whether this variable must be supplied when running the workflow.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    /// Placeholder text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    /// Help text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub help: Option<String>,
    /// Example values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub examples: Option<Vec<String>>,
    /// Validation constraints.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation: Option<WorkflowVariableValidation>,
}

/// Deliverable declared by a workflow template.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowDeliverable {
    /// Deliverable file type.
    #[serde(rename = "type")]
    pub deliverable_type: String,
    /// Optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Tools configuration on a workflow template.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkflowTools {
    /// Enable code execution.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_execution: Option<bool>,
    /// Enable screenshots.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screenshots: Option<bool>,
    /// Enable browser use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub browser_use: Option<bool>,
    /// Enable charts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charts: Option<bool>,
}

/// Workflow summary or detail object.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Workflow {
    /// Unique workflow slug.
    pub slug: String,
    /// Version number.
    pub version: Option<u32>,
    /// Industry/domain vertical.
    pub vertical: Option<String>,
    /// Tags.
    pub tags: Option<Vec<String>>,
    /// Workflow title.
    pub title: Option<String>,
    /// Optional subtitle.
    pub subtitle: Option<String>,
    /// Optional description.
    pub description: Option<String>,
    /// Whether featured as popular.
    pub popular: Option<bool>,
    /// Recommended DeepResearch mode (`"fast"`, `"standard"`, `"heavy"`, `"max"`).
    pub recommended_mode: Option<String>,
    /// Estimated run time description.
    pub estimated_time: Option<String>,
    /// Whether this is a Valyu-authored workflow.
    pub is_valyu: Option<bool>,
    /// Owning organization ID (null for Valyu-authored workflows).
    pub owner_org_id: Option<String>,
    /// Declared template variables.
    pub variables: Option<Vec<WorkflowVariable>>,
    /// Declared deliverables.
    pub deliverables: Option<Vec<WorkflowDeliverable>>,
    /// ISO 8601 creation timestamp.
    pub created_at: Option<String>,
    /// ISO 8601 last update timestamp.
    pub updated_at: Option<String>,
    /// Prompt template (present on detail or `expand=true`).
    pub prompt: Option<String>,
    /// Research strategy template.
    pub strategy: Option<String>,
    /// Report format template.
    pub report_format: Option<String>,
    /// Default tools configuration.
    pub tools: Option<WorkflowTools>,
    /// Version changelog.
    pub changelog: Option<String>,
}

/// Summary of a single workflow version.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WorkflowVersionSummary {
    /// Version number.
    pub version: u32,
    /// Recommended mode.
    pub recommended_mode: Option<String>,
    /// Estimated time.
    pub estimated_time: Option<String>,
    /// Changelog for this version.
    pub changelog: Option<String>,
    /// ISO 8601 creation timestamp.
    pub created_at: Option<String>,
    /// Whether this is the current active version.
    pub is_current: Option<bool>,
}

/// Resolved workflow template returned by `workflows_preview`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ResolvedWorkflowTemplate {
    /// Resolved input/query.
    pub input: Option<String>,
    /// Resolved research strategy.
    pub research_strategy: Option<String>,
    /// Resolved report format.
    pub report_format: Option<String>,
    /// Resolved deliverables.
    pub deliverables: Option<Vec<WorkflowDeliverable>>,
    /// Resolved DeepResearch mode.
    pub mode: Option<String>,
    /// Resolved tools configuration.
    pub tools: Option<WorkflowTools>,
}

/// Template version payload for creating or updating a workflow.
#[derive(Debug, Clone, Serialize)]
pub struct WorkflowVersionInput {
    /// Prompt template with `{variable}` placeholders.
    pub prompt: String,
    /// Research strategy template.
    pub strategy: String,
    /// Report format template.
    pub report_format: String,
    /// Declared variables.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Vec<WorkflowVariable>>,
    /// Declared deliverables.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deliverables: Option<Vec<WorkflowDeliverable>>,
    /// Tools configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<WorkflowTools>,
    /// Recommended DeepResearch mode.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommended_mode: Option<String>,
    /// Estimated time string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estimated_time: Option<String>,
    /// Changelog describing the version (required when publishing a new version via update).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changelog: Option<String>,
}

/// Query options for `GET /v1/workflows`.
#[derive(Debug, Clone, Default)]
pub struct WorkflowsListOptions {
    /// Filter by vertical.
    pub vertical: Option<String>,
    /// Filter by ownership scope (`"valyu"`, `"org"`, or `"all"`).
    pub scope: Option<String>,
    /// Free-text search query.
    pub q: Option<String>,
    /// Filter by tags.
    pub tags: Option<Vec<String>>,
    /// Maximum number of workflows to return.
    pub limit: Option<u32>,
    /// Include full template fields (`prompt`, `strategy`, `report_format`).
    pub expand: Option<bool>,
}

/// Request body for `POST /v1/workflows`.
#[derive(Debug, Clone, Serialize)]
pub struct WorkflowCreateRequest {
    /// Unique workflow slug.
    pub slug: String,
    /// Workflow title.
    pub title: String,
    /// Initial template version.
    pub version: WorkflowVersionInput,
    /// Optional subtitle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// Optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional vertical.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vertical: Option<String>,
    /// Optional tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Optional icon name/URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

/// Request body for `PATCH /v1/workflows/{slug}`.
#[derive(Debug, Clone, Serialize, Default)]
pub struct WorkflowUpdateRequest {
    /// Updated title.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Updated subtitle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// Updated description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Updated vertical.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vertical: Option<String>,
    /// Updated tags.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
    /// Updated icon.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// New template version to publish (append-only; requires `changelog`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<WorkflowVersionInput>,
    /// Whether to make the newly published version current.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set_current: Option<bool>,
}

/// Request body for `POST /v1/workflows/{slug}/preview`.
#[derive(Debug, Clone, Serialize, Default)]
pub struct WorkflowPreviewRequest {
    /// Variable values to substitute into the template.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow_params: Option<serde_json::Value>,
    /// Specific workflow version to preview (defaults to current).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workflow_version: Option<u32>,
}

/// Response from `GET /v1/workflows`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WorkflowsListResponse {
    /// Matching workflows.
    #[serde(default)]
    pub workflows: Vec<Workflow>,
    /// Total count, if returned.
    pub total: Option<i64>,
    /// Pagination cursor.
    pub next_cursor: Option<String>,
    /// Available verticals.
    pub verticals: Option<Vec<String>>,
}

/// Response from `GET /v1/workflows/{slug}/versions`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WorkflowVersionsResponse {
    /// Workflow slug.
    pub slug: Option<String>,
    /// Version history entries.
    #[serde(default)]
    pub versions: Vec<WorkflowVersionSummary>,
}

/// Response from `POST /v1/workflows/{slug}/preview`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WorkflowPreviewResponse {
    /// Workflow slug and version info.
    pub workflow: Option<crate::types::WorkflowRunInfo>,
    /// Resolved template fields.
    pub resolved: Option<ResolvedWorkflowTemplate>,
    /// Estimated credit cost, if available.
    pub estimated_credits: Option<f64>,
}

/// Response from `DELETE /v1/workflows/{slug}`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WorkflowDeleteResponse {
    /// Deleted workflow slug.
    pub slug: Option<String>,
    /// ISO 8601 soft-deletion timestamp.
    pub deleted_at: Option<String>,
}
