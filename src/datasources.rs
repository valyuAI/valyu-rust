//! Type definitions for the Valyu Datasources API (`/v1/datasources`).

use serde::{Deserialize, Serialize};

/// Pricing information for a datasource.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DatasourcePricing {
    /// Cost per million tokens.
    pub cpm: f64,
}

/// Temporal coverage window of a datasource.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DatasourceCoverage {
    /// ISO 8601 start date-time, if bounded.
    pub start_date: Option<String>,
    /// ISO 8601 end date-time, if bounded.
    pub end_date: Option<String>,
}

/// Metadata for a single Valyu datasource.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Datasource {
    /// Unique datasource identifier (e.g., `"valyu/valyu-arxiv"`).
    pub id: String,
    /// Human-readable name.
    pub name: String,
    /// Description of the datasource.
    pub description: String,
    /// Category ID (e.g., `"research"`, `"healthcare"`, `"markets"`).
    pub category: String,
    /// Datasource type (e.g., `"paper"`, `"dataset"`).
    #[serde(rename = "type")]
    pub datasource_type: String,
    /// Supported modalities (e.g., `"text"`, `"images"`, `"tabular"`).
    #[serde(default)]
    pub modality: Vec<String>,
    /// Topics covered.
    #[serde(default)]
    pub topics: Vec<String>,
    /// Languages covered.
    pub languages: Option<Vec<String>>,
    /// Underlying source publisher.
    pub source: Option<String>,
    /// Example queries for this datasource.
    #[serde(default)]
    pub example_queries: Vec<String>,
    /// Pricing metadata.
    pub pricing: Option<DatasourcePricing>,
    /// JSON schema for structured responses, if applicable.
    pub response_schema: Option<serde_json::Value>,
    /// Update frequency (e.g., `"Realtime"`, `"Daily"`, `"Monthly"`).
    pub update_frequency: Option<String>,
    /// Approximate record/document count.
    pub size: Option<i64>,
    /// Date coverage range.
    pub coverage: Option<DatasourceCoverage>,
}

/// Metadata for a datasource category.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DatasourceCategory {
    /// Category identifier.
    pub id: String,
    /// Human-readable category name.
    pub name: String,
    /// Category description.
    pub description: String,
    /// Number of datasets in this category.
    pub dataset_count: i32,
}

/// Response from `GET /v1/datasources`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DatasourcesListResponse {
    /// Whether the request succeeded.
    #[serde(default)]
    pub success: bool,
    /// Matching datasources.
    pub datasources: Option<Vec<Datasource>>,
    /// Error message if failed.
    pub error: Option<String>,
}

/// Response from `GET /v1/datasources/categories`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DatasourcesCategoriesResponse {
    /// Whether the request succeeded.
    #[serde(default)]
    pub success: bool,
    /// Available categories.
    pub categories: Option<Vec<DatasourceCategory>>,
    /// Error message if failed.
    pub error: Option<String>,
}
