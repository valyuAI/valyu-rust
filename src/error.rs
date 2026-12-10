//! Error types for the Valyu SDK.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Structured detail from a 429 rate-limit response.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct RateLimitDetail {
    /// Seconds to wait before retrying (from body `retry_after` or `Retry-After` header).
    pub retry_after: u64,
    /// The caller's current plan name.
    pub plan: Option<String>,
    /// Endpoint rate-limit information, when supplied by the server.
    pub limit: Option<RateLimitEndpoint>,
    /// Self-serve upgrade link, when a higher tier is offered.
    pub upgrade_url: Option<String>,
    /// Sales contact link, when no self-serve upgrade applies.
    pub contact_url: Option<String>,
}

/// Endpoint limit detail inside [`RateLimitDetail`].
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct RateLimitEndpoint {
    /// Endpoint identifier.
    pub endpoint: String,
    /// Maximum requests per second allowed.
    pub requests_per_second: f64,
}

/// Per-field validation error returned in RFC 9457 problem responses.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct FieldError {
    /// Dotted field path (e.g. `deep_research.settings.urls`).
    pub field: String,
    /// Short error description for this field.
    pub error: String,
}

/// Structured RFC 9457 problem response (used by the Monitor API and newer endpoints).
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct ProblemDetail {
    /// HTTP status code.
    pub status: u16,
    /// Machine-readable error code (e.g. `monitor_exists`, `subscription_required`).
    pub code: Option<String>,
    /// Human-readable error message.
    pub detail: String,
    /// Actionable hint from the API, if provided.
    pub hint: Option<String>,
    /// Whether retrying the request may succeed.
    pub retryable: Option<bool>,
    /// Request / transaction identifier (`instance` or `X-Valyu-Tx-Id`).
    pub request_id: Option<String>,
    /// Per-field validation errors.
    pub field_errors: Option<Vec<FieldError>>,
    /// Structured recovery hints (e.g. `monitor_id`, `upgrade_url`, `limit`).
    pub recovery: Option<serde_json::Value>,
    /// Rate-limit detail when status is 429.
    pub rate_limit: Option<RateLimitDetail>,
}

/// Errors that can occur when using the Valyu SDK.
///
/// Marked `#[non_exhaustive]`: new variants may be added in minor releases, so
/// a `match` on it needs a wildcard arm.
#[derive(Error, Debug)]
#[non_exhaustive]
pub enum ValyuError {
    /// HTTP request failed.
    #[error("HTTP request failed: {0}")]
    RequestFailed(#[from] reqwest::Error),

    /// API returned an error response.
    #[error("API error: {0}")]
    ApiError(String),

    /// API returned a structured RFC 9457 problem (e.g. Monitor API).
    #[error("{}", problem_message(.0))]
    Problem(Box<ProblemDetail>),

    /// Failed to parse API response.
    #[error("Failed to parse API response: {0}")]
    ParseError(String),

    /// Invalid or missing API key.
    #[error("Invalid API key provided")]
    InvalidApiKey,

    /// Invalid request parameters.
    #[error("Invalid request parameters: {0}")]
    InvalidRequest(String),

    /// Rate limit exceeded.
    #[error("Rate limit exceeded")]
    RateLimitExceeded,

    /// Rate limit exceeded with structured retry details.
    #[error("Rate limit exceeded (retry after {}s)", .0.retry_after)]
    RateLimitWithDetail(Box<RateLimitDetail>),

    /// Service unavailable.
    #[error("Service unavailable")]
    ServiceUnavailable,
}

fn problem_message(problem: &ProblemDetail) -> String {
    let message = format!("API error ({}): {}", problem.status, problem.detail);
    match problem.hint.as_deref() {
        Some(hint) if !hint.is_empty() => {
            let stop = if problem.detail.ends_with(['.', '!', '?']) {
                ""
            } else {
                "."
            };
            format!("{message}{stop} {hint}")
        }
        _ => message,
    }
}

/// Result type alias for Valyu SDK operations.
pub type Result<T> = std::result::Result<T, ValyuError>;
