# Valyu Rust SDK

[![Crates.io](https://img.shields.io/crates/v/valyu.svg)](https://crates.io/crates/valyu)
[![Documentation](https://docs.rs/valyu/badge.svg)](https://docs.rs/valyu)
[![License](https://img.shields.io/crates/l/valyu.svg)](https://github.com/valyuAI/valyu-rust/blob/main/LICENSE)
[![Alpha](https://img.shields.io/badge/status-alpha-orange.svg)](https://github.com/valyuAI/valyu-rust)

Official Rust SDK for the [Valyu AI API](https://valyu.ai).

**Search for AIs** - Valyu's Deepsearch API gives AI the context it needs. Integrate trusted, high-quality public and proprietary sources, with full-text multimodal retrieval.

Get **free credits** for the Valyu API when you sign up at [platform.valyu.ai](https://platform.valyu.ai)!
No credit card required.

> **⚠️ Alpha Release**: This SDK is currently in alpha. The API is stable, but some features and interfaces may change based on user feedback. We welcome your input!

## How Does It Work?

We do all the heavy lifting for you - **one unified API** for all data:

- **Academic & Research Content** - Access millions of scholarly papers, journals, and textbooks
- **Real-time Web Search** - Get the latest information from across the internet
- **Medical Literature** - Peer-reviewed studies, clinical trials, and regulatory documents
- **Structured Financial Data** - Stock prices, market data, and financial metrics
- **Intelligent Reranking** - Results across all sources are automatically sorted by relevance
- **Transparent Pricing** - Pay only for what you use with clear CPM (cost per thousand) pricing

## Features

- **Type-safe API**: Full type coverage with serde support for all API endpoints
- **Async/await**: Built on tokio and reqwest for efficient async operations
- **Builder pattern**: Fluent interface for constructing complex search requests
- **Comprehensive error handling**: Detailed error types for all failure scenarios
- **Full API coverage**: Search, Contents (sync and async jobs), Answer, DeepResearch (with deliverables, batches and workflows), Datasources, and Monitor
- **Webhook verification**: Constant-time Standard Webhooks and `X-Valyu-Signature` verification
- **Well documented**: Extensive documentation with examples for all features
- **Production ready**: Designed for reliability and ease of use in production environments

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
valyu = "0.4"
tokio = { version = "1", features = ["full"] }
```

Get your API key from [platform.valyu.ai](https://platform.valyu.ai).

## Quick Start

### Basic Usage

```rust
use valyu::ValyuClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create a client with your API key
    let client = ValyuClient::new("your-api-key");

    // Perform a simple search
    let response = client.search("quantum computing").await?;

    // Process results
    if let Some(results) = &response.results {
        for result in results {
            println!("{}: {}",
                result.title.as_deref().unwrap_or("Untitled"),
                result.url.as_deref().unwrap_or("No URL")
            );
        }
    }

    Ok(())
}
```

### Advanced Usage with Builder Pattern

```rust
use valyu::{ValyuClient, DeepSearchRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = ValyuClient::new("your-api-key");

    // Build a custom search request with specific parameters
    let request = DeepSearchRequest::new("artificial intelligence")
        .with_max_results(10)
        .with_search_type("web")
        .with_fast_mode(true)
        .with_response_length("medium")
        .with_relevance_threshold(0.7)
        .with_date_range("2024-01-01", "2024-12-31");

    let response = client.deep_search(&request).await?;

    println!("Transaction ID: {}", response.tx_id.as_deref().unwrap_or("N/A"));
    println!("Cost: ${:.4}", response.total_deduction_dollars.unwrap_or(0.0));

    Ok(())
}
```

## Authentication

Set your API key in one of these ways:

### Environment Variable (Recommended)

```bash
export VALYU_API_KEY="your-api-key-here"
```

Then in your code:

```rust
use std::env;
use valyu::ValyuClient;

let api_key = env::var("VALYU_API_KEY").expect("VALYU_API_KEY must be set");
let client = ValyuClient::new(api_key);
```

### Direct Initialization

```rust
use valyu::ValyuClient;

let client = ValyuClient::new("your-api-key-here");
```

### Using .env File

For local development, use the `dotenvy` crate:

```toml
[dependencies]
dotenvy = "0.15"
```

```rust
use std::env;
use valyu::ValyuClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let api_key = env::var("VALYU_API_KEY")?;
    let client = ValyuClient::new(api_key);
    Ok(())
}
```

## Error Handling

The SDK uses a custom `ValyuError` type for detailed error handling:

```rust
use valyu::{ValyuClient, ValyuError};

#[tokio::main]
async fn main() {
    let client = ValyuClient::new("your-api-key");

    match client.search("test").await {
        Ok(response) => {
            if response.success {
                println!("Success! Found {} results",
                    response.results.as_ref().map(|r| r.len()).unwrap_or(0));
            } else {
                eprintln!("API returned error: {:?}", response.error);
            }
        }
        Err(ValyuError::InvalidApiKey) => eprintln!("Invalid API key provided"),
        Err(ValyuError::RateLimitExceeded) => eprintln!("Rate limit exceeded - please retry later"),
        Err(ValyuError::ServiceUnavailable) => eprintln!("Service temporarily unavailable"),
        Err(ValyuError::InvalidRequest(msg)) => eprintln!("Invalid request: {}", msg),
        Err(e) => eprintln!("Error: {}", e),
    }
}
```

### Custom HTTP Client Configuration

```rust
use valyu::ValyuClient;
use std::time::Duration;

let http_client = reqwest::Client::builder()
    .timeout(Duration::from_secs(30))
    .build()
    .unwrap();

let client = ValyuClient::with_client("your-api-key", http_client);
```

## API Reference

### ValyuClient

The main client for interacting with the Valyu API.

#### Methods

- `new(api_key: impl Into<String>) -> Self` - Create a new client with an API key
- `with_base_url(api_key, base_url) -> Self` - Create client with custom base URL
- `with_client(api_key, reqwest::Client) -> Self` - Create client with custom HTTP client
- `search(query: impl Into<String>) -> Result<DeepSearchResponse>` - Simple search with default settings
- `deep_search(request: &DeepSearchRequest) -> Result<DeepSearchResponse>` - Advanced search with custom parameters
- `contents(request: &ContentsRequest) -> Result<ContentsResponse>` - Extract content from URLs
- `answer(request: &AnswerRequest) -> Result<AnswerResponse>` - Get AI-powered answers
- `ask(query: impl Into<String>) -> Result<AnswerResponse>` - Simple answer with defaults
- `deepresearch_create(request: &DeepResearchCreateRequest) -> Result<DeepResearchCreateResponse>` - Create async research task
- `deepresearch_status(task_id) -> Result<DeepResearchStatusResponse>` - Get task status
- `deepresearch_wait(task_id, poll_interval_secs, max_wait_secs) -> Result<DeepResearchStatusResponse>` - Wait for task completion
- `deepresearch_list(api_key_id, limit) -> Result<DeepResearchListResponse>` - List tasks
- `deepresearch_cancel(task_id) -> Result<DeepResearchOperationResponse>` - Cancel running task
- `deepresearch_delete(task_id) -> Result<DeepResearchOperationResponse>` - Delete task
- `research(query: impl Into<String>) -> Result<DeepResearchCreateResponse>` - Simple research with defaults
- `contents_async`, `get_contents_job`, `wait_for_contents_job` - Async Contents jobs
- `batch_create`, `batch_status`, `batch_add_tasks`, `batch_list_tasks`, `batch_cancel`, `batch_list`, `batch_wait` - DeepResearch batches
- `datasources_list`, `datasources_categories` - Browse available datasources
- `workflows_list`, `workflows_get`, `workflows_versions`, `workflows_preview`, `workflows_create`, `workflows_update`, `workflows_delete` - DeepResearch workflow templates
- `monitor_*` - Monitor API (see [Monitor](#monitor))

`with_max_rate_limit_retries(n)` sets how many times a `429` response is retried automatically (default 2, honouring `Retry-After`; 0 disables).

### DeepSearchRequest

Builder for constructing search requests with optional parameters.

#### Constructor

- `new(query: impl Into<String>) -> Self` - Create a new request with just a query

#### Builder Methods

- `with_max_results(max: u8) -> Self` - Set max results (1-20)
- `with_search_type(type: impl Into<String>) -> Self` - Set search type: "all", "web", or "proprietary"
- `with_fast_mode(enabled: bool) -> Self` - Enable fast mode for reduced latency
- `with_response_length(length: impl Into<String>) -> Self` - Set response length: "short", "medium", "large", or "max"
- `with_relevance_threshold(threshold: f64) -> Self` - Set relevance threshold (0.0-1.0)
- `with_included_sources(sources: Vec<String>) -> Self` - Specify sources to include
- `with_excluded_sources(sources: Vec<String>) -> Self` - Specify sources to exclude
- `with_date_range(start: impl Into<String>, end: impl Into<String>) -> Self` - Set date range (YYYY-MM-DD format)
- `with_max_price(price: f64) -> Self` - Set maximum CPM price
- `with_category(category: impl Into<String>) -> Self` - Set category filter
- `with_country_code(code: impl Into<String>) -> Self` - Set country code (2-letter ISO)
- `with_is_tool_call(is_tool_call: bool) -> Self` - Set whether this is a tool call

### ContentsRequest

Builder for URL content extraction requests.

#### Constructor

- `new(urls: Vec<String>) -> Self` - Create request with URLs (1-10)

#### Builder Methods

- `with_response_length(length: impl Into<String>) -> Self` - Set response length preset
- `with_custom_response_length(chars: i32) -> Self` - Set custom character limit (1K-1M)
- `with_extract_effort(effort: impl Into<String>) -> Self` - Set extraction effort: "normal", "high", or "auto"
- `with_summary(enabled: bool) -> Self` - Enable/disable default summarization
- `with_summary_instructions(instructions: impl Into<String>) -> Self` - Set custom summary instructions
- `with_summary_schema(schema: serde_json::Value) -> Self` - Set JSON schema for structured extraction
- `with_max_price_dollars(max_price: f64) -> Self` - Set maximum price in dollars

### AnswerRequest

Builder for AI-powered answer requests.

#### Constructor

- `new(query: impl Into<String>) -> Self` - Create request with query

#### Builder Methods

- `with_system_instructions(instructions: impl Into<String>) -> Self` - Set custom AI instructions (max 2000 chars)
- `with_structured_output(schema: serde_json::Value) -> Self` - Set JSON schema for structured response
- `with_search_type(type: impl Into<String>) -> Self` - Set search type: "all", "web", or "proprietary"
- `with_fast_mode(enabled: bool) -> Self` - Enable fast mode
- `with_data_max_price(price: f64) -> Self` - Set maximum data CPM price
- `with_included_sources(sources: Vec<String>) -> Self` - Set included sources
- `with_excluded_sources(sources: Vec<String>) -> Self` - Set excluded sources
- `with_date_range(start, end) -> Self` - Set date range filter
- `with_country_code(code: impl Into<String>) -> Self` - Set country code

### Response Types

#### DeepSearchResponse

Fields:
- `success: bool` - Whether the request succeeded
- `error: Option<String>` - Error message if failed
- `tx_id: Option<String>` - Transaction ID
- `query: Option<String>` - The search query
- `results: Option<Vec<SearchResult>>` - Array of search results
- `results_by_source: Option<ResultsBySource>` - Breakdown of results by source
- `total_deduction_dollars: Option<f64>` - Cost in dollars
- `total_characters: Option<i32>` - Total characters in results

#### SearchResult

Individual search result with fields including:
- `title: Option<String>` - Result title
- `url: Option<String>` - Result URL
- `content: Option<String>` - Result content/snippet
- `source: Option<String>` - Source type
- `publication_date: Option<String>` - Publication date
- `authors: Option<Vec<String>>` - List of authors
- `citation: Option<String>` - Citation information
- And more...

#### ContentsResponse

Fields:
- `success: bool` - Whether request succeeded
- `results: Option<Vec<ContentResult>>` - Extracted content results
- `urls_requested: Option<i32>` - Number of URLs requested
- `urls_processed: Option<i32>` - Number successfully processed
- `urls_failed: Option<i32>` - Number that failed
- `total_cost_dollars: Option<f64>` - Total cost

#### AnswerResponse

Fields:
- `success: bool` - Whether request succeeded
- `contents: Option<serde_json::Value>` - AI-generated answer (string or structured)
- `data_type: Option<String>` - "unstructured" or "structured"
- `search_results: Option<Vec<AnswerSearchResult>>` - Sources used
- `search_metadata: Option<AnswerSearchMetadata>` - Search metadata
- `ai_usage: Option<AiUsage>` - Token usage statistics
- `cost: Option<AnswerCost>` - Cost breakdown (search + AI)

### DeepResearchCreateRequest

Builder for creating comprehensive async research tasks.

#### Constructor

- `new(query: impl Into<String>) -> Self` - Create a new research request

#### Builder Methods

- `with_mode(mode: DeepResearchMode) -> Self` - Set research mode: `Instant`, `Fast`, `Standard`, `Heavy`, or `Max`
- `with_output_formats(formats: Vec<String>) -> Self` - Set output formats: ["markdown"], ["markdown", "pdf"]
- `with_structured_output(schema: serde_json::Value) -> Self` - Use JSON schema for structured output
- `with_strategy(strategy: impl Into<String>) -> Self` - Set natural language research strategy
- `with_search(config: DeepResearchSearchConfig) -> Self` - Set search configuration
- `with_urls(urls: Vec<String>) -> Self` - Add URLs to extract content from (max 10)
- `with_files(files: Vec<DeepResearchFileAttachment>) -> Self` - Add file attachments (max 10)
- `with_deliverables(items) -> Self` - Request file deliverables (CSV, XLSX, PPTX, DOCX, PDF; max 10)
- `with_mcp_servers(servers: Vec<DeepResearchMCPServerConfig>) -> Self` - Add MCP servers (max 5)
- `with_code_execution(enabled: bool) -> Self` - Enable/disable code execution
- `with_previous_reports(ids: Vec<String>) -> Self` - Use previous reports as context (max 3)
- `with_webhook_url(url: impl Into<String>) -> Self` - Set webhook for completion notification
- `with_metadata(metadata: serde_json::Value) -> Self` - Set custom metadata

### DeepResearchMode

Research mode options (see [docs.valyu.ai](https://docs.valyu.ai) for current pricing):
- `Instant` - Short cited answer
- `Fast` - Quick lookups, simple questions
- `Standard` - Balanced research depth (default)
- `Heavy` - Comprehensive analysis
- `Max` - Deepest research tier
- `Lite` - Deprecated alias for `Standard` (sent as `"standard"`)

### Deliverables

Request generated files alongside the report. Each entry is a file type string or a structured `Deliverable`:

```rust
use valyu::{DeepResearchCreateRequest, Deliverable, DeliverableInput, DeliverableType};

let request = DeepResearchCreateRequest::new("Phase 3 obesity trials since 2024")
    .with_deliverables([
        DeliverableInput::from(DeliverableType::Csv),
        Deliverable::new(DeliverableType::Xlsx, "One row per trial")
            .with_columns(["NCT ID", "Sponsor", "Phase"])
            .with_sheet_name("Trials")
            .into(),
    ]);
```

Completed files arrive on `DeepResearchStatusResponse::deliverables` as `DeliverableResult`s with a `url` and a `status` (`DeliverableStatus::Completed`, `Failed` or `Pending`). A failed deliverable does not fail the report. `with_deliverables` also still accepts the `Vec<serde_json::Value>` form from 0.3.x.

### DeepResearchStatusResponse

Fields:
- `success: bool` - Whether request succeeded
- `deepresearch_id: Option<String>` - Task identifier
- `status: Option<DeepResearchStatus>` - Current status: Queued, Running, AwaitingInput, Paused, Completed, Failed, Cancelled
- `query: Option<String>` - Original query
- `mode: Option<DeepResearchMode>` - Research mode used
- `progress: Option<DeepResearchProgress>` - Current/total steps (when running)
- `output: Option<serde_json::Value>` - Research output (when completed)
- `pdf_url: Option<String>` - PDF download URL (if requested)
- `images: Option<Vec<DeepResearchImage>>` - Generated images
- `deliverables: Option<Vec<DeliverableResult>>` - Generated files
- `sources: Option<Vec<DeepResearchSource>>` - Sources used
- `usage: Option<DeepResearchUsage>` - Cost breakdown

## Monitor

A monitor is a standing query. Every newly processed item from the academic sources (`arxiv`, `pubmed`, `biorxiv`, `medrxiv`, `chemrxiv`, `clinicaltrials`, `patents_us`, `patents_eu`) is scored against your active monitors, and a match is recorded as an alert. Monitor is available on every plan until 1 January 2027, billed in credits; from then it needs a subscription plan. It works with every API key, including a budget-capped one. A monitor's spend counts against the cap of the key that created it, so a capped key is the recommended way to bound what a monitor can spend.

A monitor has three independent, optional features, each off (`null`) by default:

- **`digest`** (`with_digest(MonitorDigest)`): when you hear about matches. Off, each match is delivered as it happens; on, matches are batched and delivered once per run (`MonitorDigest::daily()`, `weekly([1, 4])`, `monthly([1])`, with `with_at("08:00")` and `with_timezone("Europe/London")`; an empty `MonitorDigest::new()` is daily at 09:00 UTC).
- **`deep_research`** (`with_deep_research(MonitorDeepResearchOptions)`): off, each match is an alert only; on, a paid DeepResearch task runs per match, or one per digest run. `MonitorDeepResearchOptions::new()` turns it on with the defaults.
- **`extract`** (`with_extract(MonitorExtract)`): structured JSON per match instead of research.

On update, `clear_digest()` and `clear_deep_research()` send `null` to turn a feature off; research keeps its stored mode, brief and settings for when you turn it on again. On the returned `Monitor`, `digest` and `deep_research` are `None` while off.

An active monitor is charged per UTC day for the sources it watches: `arxiv` 40 credits, `pubmed` 20, the other six 5 each. Pin sources with `with_sources`; omitting them watches all 8 for 90 credits/day. `with_email_recipients` takes the account emails of members of your own organisation; any other address is rejected with `422 email_recipient_not_member`.

```rust
use valyu::{
    MonitorAlertStatus, MonitorAlertsListOptions, MonitorCreateRequest,
    MonitorDeepResearchOptions, MonitorDigest, MonitorExtract, MonitorMode, MonitorUpdateRequest,
    ValyuClient,
};

let client = ValyuClient::from_env()?;

// Alerts only, pushed to a webhook
let monitor = client
    .monitor_create(
        &MonitorCreateRequest::new("in vivo CRISPR base editing")
            .with_name("CRISPR delivery")
            .with_sources(["arxiv", "biorxiv"]) // 40 + 5 = 45 credits/day; omitted = all 8 = 90 credits/day
            .with_webhook_url("https://example.com/hooks/valyu"),
    )
    .await?;
// Store this now: it is only returned on create, webhook URL change and rotation.
let webhook_secret = monitor.webhook_secret.clone();

// Switch to a weekly research digest on Mondays and Thursdays at 08:00 London time
client
    .monitor_update(
        &monitor.id,
        &MonitorUpdateRequest::new()
            .with_digest(
                MonitorDigest::weekly([1, 4])
                    .with_at("08:00")
                    .with_timezone("Europe/London"),
            )
            .with_deep_research(MonitorDeepResearchOptions::new().with_mode(MonitorMode::Fast)),
    )
    .await?;

// Back to alerts only, still batched in the weekly digest
client
    .monitor_update(&monitor.id, &MonitorUpdateRequest::new().clear_deep_research())
    .await?;

// Pull alerts that started research
let alerts = client
    .monitor_alerts_list(Some(&MonitorAlertsListOptions {
        monitor_id: Some(monitor.id.clone()),
        status: Some(MonitorAlertStatus::Started),
        ..Default::default()
    }))
    .await?;
for alert in &alerts.alerts {
    // Poll alert.deepresearch_id with deepresearch_status, using the key that created the monitor
    println!("{:?} {:?} {:?}", alert.item.title, alert.score, alert.deepresearch_id);
}

client.monitor_pause(&monitor.id).await?;
client.monitor_resume(&monitor.id).await?;

// JSON output: each match read into a schema (2 credits per match), on `alert.extracted`
let trials = client
    .monitor_create(
        &MonitorCreateRequest::new("Phase 3 trials of GLP-1 drugs")
            .with_sources(["clinicaltrials"])
            .with_extract(MonitorExtract::new(serde_json::json!({
                "type": "object",
                "properties": {
                    "sponsor": { "type": "string" },
                    "enrollment": { "type": "integer", "nullable": true }
                }
            }))),
    )
    .await?;
```

JSON output cannot be combined with DeepResearch or a digest. Turn it off later with `MonitorUpdateRequest::new().clear_extract()`.

| Method | Route |
|---|---|
| `monitor_create(&MonitorCreateRequest)` | `POST /v1/monitor` |
| `monitor_list(Option<&MonitorListOptions>)` | `GET /v1/monitor` |
| `monitor_get(id)` | `GET /v1/monitor/{id}` |
| `monitor_update(id, &MonitorUpdateRequest)` | `PATCH /v1/monitor/{id}` |
| `monitor_pause(id)` / `monitor_resume(id)` | `PATCH /v1/monitor/{id}` with `active` |
| `monitor_delete(id)` | `DELETE /v1/monitor/{id}` |
| `monitor_test_webhook(id)` | `POST /v1/monitor/{id}/webhook/test` |
| `monitor_rotate_webhook_secret(id)` | `POST /v1/monitor/{id}/webhook/rotate` |
| `monitor_alerts_list(Option<&MonitorAlertsListOptions>)` | `GET /v1/monitor/alerts` |
| `monitor_alerts_get(alert_id)` | `GET /v1/monitor/alerts/{id}` |
| `monitor_feedback_submit(alert_id, &MonitorFeedbackRequest)` | `POST /v1/monitor/alerts/{id}/feedback` |
| `monitor_feedback_get(alert_id)` | `GET /v1/monitor/alerts/{id}/feedback` |
| `monitor_feedback_delete(alert_id)` | `DELETE /v1/monitor/alerts/{id}/feedback` |
| `monitor_feedback_list(monitor_id, limit)` | `GET /v1/monitor/{id}/feedback` |

On `MonitorUpdateRequest`, `with_*` sets a field and `clear_*` sends an explicit `null` (for example `clear_name()`, `clear_webhook_url()`, `clear_sources()` to watch every source, `clear_digest()`, `clear_deep_research()`). Fields you do not touch are not sent.

String-valued fields (`MonitorDigestEvery`, `MonitorMode`, `MonitorAlertStatus`, `MonitorPausedReason`) are enums with an `Other(String)` fallback, so a value added by the API later deserializes instead of failing and round-trips unchanged. Fields the API adds later are kept in `extra` on `Monitor`, `MonitorAlert` and `MonitorAlertItem` (for example `alert.item.extra["nct_id"]`). Errors from the Monitor API are `ValyuError::Problem` with the RFC 9457 `code`, `hint`, `field_errors` and `recovery` (for example `recovery.monitor_id` on `409 monitor_exists`); its message includes the hint.

When the creating key's spend cap or the organisation's balance cannot pay a monitor's charge, the system pauses it (`active: false`) and sets `paused_reason` to `MonitorPausedReason::SpendCapReached` or `MonitorPausedReason::InsufficientCredits` (or, from 1 January 2027, `MonitorPausedReason::SubscriptionRequired` for an organisation without a subscription plan). `paused_reason` is `None` while the monitor is active and when you paused it yourself (`monitor_pause` or `pause_at`). `monitor_create` and `monitor_resume` return `402` with code `spend_cap_reached` or `insufficient_credits` when today's charge cannot be paid: raise the key's spend cap on the platform API keys page, or top up, then try again. From 1 January 2027 an organisation without a subscription plan gets `403 subscription_required` on every Monitor call, create and resume included, with `recovery.upgrade_url` to subscribe.

A create retried after its first attempt succeeded returns `409 monitor_exists`, and the webhook secret went to the lost response: call `monitor_rotate_webhook_secret(recovery.monitor_id)` to get a new one on `webhook_secret`.

`monitor_test_webhook` sends a signed `monitor.test` event once and reports how your endpoint answered in `delivered`, `receiver_status_code` and `receiver_error`.

### Verifying Monitor webhooks

Every delivery is signed twice with the monitor's `webhook_secret`: with [Standard Webhooks](https://www.standardwebhooks.com/) headers (`webhook-id`, `webhook-timestamp`, `webhook-signature`) and with the original `X-Valyu-Signature` / `X-Valyu-Timestamp` headers. Verify the **raw** request body before parsing it. `verify_monitor_webhook` does it in one call from the request headers: any iterator of `(name, value)` pairs, including `http::HeaderMap` (`req.headers()` in axum, hyper or actix). It checks the Standard Webhooks signature and falls back to the Valyu one.

```rust
use valyu::verify_monitor_webhook;

fn handle(raw_body: &[u8], headers: &http::HeaderMap, webhook_secret: &str) -> bool {
    verify_monitor_webhook(raw_body, headers, webhook_secret) // false: reject with 401
}
```

To check one scheme from individual header values, use `verify_monitor_webhook_signature`:

```rust
use valyu::{verify_monitor_webhook_signature, MonitorWebhookEvent, MonitorWebhookVerifyOptions};

fn handle_delivery(
    raw_body: &[u8],
    webhook_id: &str,        // `webhook-id` header
    webhook_timestamp: &str, // `webhook-timestamp` header
    webhook_signature: &str, // `webhook-signature` header
    webhook_secret: &str,    // from monitor_create / monitor_rotate_webhook_secret
) -> Option<MonitorWebhookEvent> {
    let options = MonitorWebhookVerifyOptions::new().with_webhook_id(webhook_id);
    if !verify_monitor_webhook_signature(raw_body, webhook_signature, webhook_timestamp, webhook_secret, &options) {
        return None; // reject with 401
    }
    serde_json::from_slice(raw_body).ok()
}
```

- Standard Webhooks signatures are `v1,` + base64 HMAC-SHA256 over `"<webhook-id>.<timestamp>.<raw body>"`, keyed with the base64-decoded secret (a `whsec_` prefix is accepted). Any one of several space-separated signatures may match.
- For the legacy headers, use `MonitorWebhookVerifyOptions::new()` without a webhook id and pass `X-Valyu-Signature` and `X-Valyu-Timestamp`.
- Timestamps more than 300 seconds from now are rejected; change this with `with_tolerance_seconds`.
- Verification compares in constant time and returns `false` (never panics) for empty, malformed or non-UTF-8 input.
- Deliveries are at least once: deduplicate on `webhook-id`.
- Clinical trials and patents: Clinical trial alerts also carry `alert.clinical_trial`: `nct_id`, `is_new` (a new registration or an update), `overall_status`, `phases`, `enrollment`, `has_results` and `changes` (each tracked field that moved since the trial's previous revision, with `from` and `to`). One alert is one registry revision, so a study can alert more than once. Patent alerts carry `alert.patent`: `patent_uid`, `patent_number`, `kind_code`, `assignee`, `filing_date` and `ipc`. Clinical trials arrive daily, US patents weekly on Tuesdays and European patents on Wednesdays.
- Webhook payloads: `MonitorWebhookEvent` parses `monitor.alert`, `monitor.digest`, `monitor.test` and `monitor.paused` bodies; unknown event types parse as `MonitorWebhookEvent::Unknown`. A digest from a monitor with research off has `deepresearch_id: None`. `MonitorWebhookEvent::Paused { monitor_id, paused_reason, paused_at }` is sent once when the system pauses a monitor for its key's spend cap, the organisation's balance or, from 1 January 2027, a missing subscription plan (the owner also gets one email).

See [`examples/monitor.rs`](./examples/monitor.rs), which also checks the published test vector.

## Examples

The repository includes several examples demonstrating different use cases:

### Basic Search

```bash
cargo run --example basic
```

```rust
use valyu::ValyuClient;

let client = ValyuClient::new("your-api-key");
let response = client.search("quantum computing").await?;

println!("Found {} results", response.results.as_ref().map(|r| r.len()).unwrap_or(0));
```

### Academic Research

Search academic papers on specific topics:

```rust
use valyu::DeepSearchRequest;

let request = DeepSearchRequest::new("transformer architecture improvements")
    .with_search_type("proprietary")
    .with_included_sources(vec!["valyu/valyu-arxiv".to_string()])
    .with_relevance_threshold(0.7)
    .with_max_results(10);

let response = client.deep_search(&request).await?;
```

### Web Search with Date Filtering

```rust
let request = DeepSearchRequest::new("AI safety developments")
    .with_search_type("web")
    .with_date_range("2024-01-01", "2024-12-31")
    .with_max_results(5);

let response = client.deep_search(&request).await?;
```

### Hybrid Search

Search both web and proprietary sources:

```rust
let request = DeepSearchRequest::new("quantum computing breakthroughs")
    .with_search_type("all")
    .with_category("technology")
    .with_relevance_threshold(0.6)
    .with_max_price(50.0);

let response = client.deep_search(&request).await?;
```

### Processing Results

```rust
let response = client.search("climate change solutions").await?;

if response.success {
    println!("Search cost: ${:.4}", response.total_deduction_dollars.unwrap_or(0.0));

    if let Some(by_source) = &response.results_by_source {
        println!("Sources: Web={:?}, Proprietary={:?}",
            by_source.web, by_source.proprietary);
    }

    if let Some(results) = &response.results {
        for (i, result) in results.iter().enumerate() {
            println!("\n{}. {}", i + 1, result.title.as_deref().unwrap_or("Untitled"));
            println!("   Source: {}", result.source.as_deref().unwrap_or("Unknown"));
            if let Some(content) = &result.content {
                println!("   Content: {}...", &content[..200.min(content.len())]);
            }
        }
    }
}
```

### Content Extraction

```bash
cargo run --example contents
```

Basic content extraction from URLs:

```rust
use valyu::ContentsRequest;

let request = ContentsRequest::new(vec![
    "https://example.com/article".to_string(),
]);

let response = client.contents(&request).await?;

if let Some(results) = &response.results {
    for result in results {
        println!("Title: {}", result.title.as_deref().unwrap_or("Untitled"));
        if let Some(content) = &result.content {
            println!("Content: {:?}", content);
        }
    }
}
```

### Content with AI Summary

```rust
let request = ContentsRequest::new(vec![
    "https://docs.python.org/3/tutorial/".to_string(),
])
.with_summary(true)
.with_response_length("max");

let response = client.contents(&request).await?;
```

### Structured Data Extraction

```rust
use serde_json::json;

let company_schema = json!({
    "type": "object",
    "properties": {
        "company_name": {"type": "string"},
        "founded_year": {"type": "integer"},
        "key_products": {
            "type": "array",
            "items": {"type": "string"},
            "maxItems": 3
        }
    }
});

let request = ContentsRequest::new(vec![
    "https://en.wikipedia.org/wiki/OpenAI".to_string(),
])
.with_summary_schema(company_schema)
.with_response_length("max");

let response = client.contents(&request).await?;
```

### AI-Powered Answers

```bash
cargo run --example answer
```

Get AI-generated answers with sources:

```rust
use valyu::AnswerRequest;

let request = AnswerRequest::new("What are the latest developments in quantum computing?")
    .with_search_type("web")
    .with_system_instructions("Focus on breakthroughs from 2024");

let response = client.answer(&request).await?;

if let Some(contents) = &response.contents {
    println!("Answer: {}", contents);
}

if let Some(sources) = &response.search_results {
    println!("\nSources ({}):", sources.len());
    for source in sources {
        println!("  - {}", source.title.as_deref().unwrap_or("Untitled"));
    }
}
```

### Structured Answer Output

```bash
cargo run --example answer_structured
```

```rust
use serde_json::json;

let schema = json!({
    "type": "object",
    "properties": {
        "summary": {"type": "string"},
        "key_points": {
            "type": "array",
            "items": {"type": "string"}
        }
    }
});

let request = AnswerRequest::new("quantum computing")
    .with_structured_output(schema);

let response = client.answer(&request).await?;
```

### Multiple URLs Processing

```rust
let request = ContentsRequest::new(vec![
    "https://www.valyu.ai/".to_string(),
    "https://docs.valyu.ai/overview".to_string(),
    "https://www.valyu.ai/blogs/why-ai-agents-and-llms-struggle-with-search-and-data-access".to_string(),
])
.with_summary_instructions("Provide key takeaways in bullet points")
.with_max_price_dollars(2.0);

let response = client.contents(&request).await?;

println!("Processed {}/{} URLs",
    response.urls_processed.unwrap_or(0),
    response.urls_requested.unwrap_or(0));
println!("Cost: ${:.4}", response.total_cost_dollars.unwrap_or(0.0));
```

### DeepResearch (Async Research Tasks)

```bash
cargo run --example deepresearch
```

Perform comprehensive async research:

```rust
use valyu::{DeepResearchCreateRequest, DeepResearchMode};

// Create a research task
let request = DeepResearchCreateRequest::new("What are the key differences between RAG and fine-tuning?")
    .with_mode(DeepResearchMode::Standard)
    .with_output_formats(vec!["markdown".to_string()]);

let task = client.deepresearch_create(&request).await?;
println!("Task created: {:?}", task.deepresearch_id);

// Wait for completion
let result = client.deepresearch_wait(
    task.deepresearch_id.as_ref().unwrap(),
    5,   // Poll every 5 seconds
    900, // Timeout after 15 minutes
).await?;

// Access results
if let Some(output) = &result.output {
    println!("Research output: {}", output);
}

if let Some(sources) = &result.sources {
    println!("Used {} sources", sources.len());
}

if let Some(usage) = &result.usage {
    println!("Total cost: ${:.4}", usage.total_cost);
}
```

### All Examples

```bash
# Basic search example
cargo run --example basic

# Advanced search with custom parameters
cargo run --example advanced

# Content extraction from URLs
cargo run --example contents

# AI-powered answers
cargo run --example answer

# Structured answer output
cargo run --example answer_structured

# DeepResearch async research tasks
cargo run --example deepresearch

# Monitor API and webhook verification
cargo run --example monitor

# Custom HTTP client configuration
cargo run --example custom_client
```

Note: You'll need to create a `.env` file with your API key:

```bash
cp .env.example .env
# Edit .env and add your VALYU_API_KEY
```

## Known Limitations

- **Retries cover rate limits only**: `429` responses are retried automatically (see `with_max_rate_limit_retries`). Other transient failures (`503`, network errors) are returned to you; retry them with your own backoff.
- **No streaming**: responses are returned as complete objects.
- **Limited client-side validation**: invalid parameters are reported by the API as errors.
- **Pre-1.0**: minor versions may contain breaking changes; see [CHANGELOG.md](./CHANGELOG.md).

## Getting Started

1. **Sign up** for a free account at [platform.valyu.ai](https://platform.valyu.ai) and get free credits
2. **Get your API key** from the dashboard
3. **Install the SDK**: Add `valyu = "0.4"` to your `Cargo.toml`
4. **Start building** with the examples above

## Documentation

- [Crate Documentation on docs.rs](https://docs.rs/valyu)
- [Valyu API Reference](https://docs.valyu.ai/api-reference/endpoint/deepsearch)
- [Valyu Platform Documentation](https://docs.valyu.ai)
- [Example Code](./examples)

## Minimum Supported Rust Version (MSRV)

The crate is tested on stable Rust. With the latest compatible dependency versions, building needs Rust 1.88 or later (required by the ICU crates that `url` depends on).

## Support

- **Documentation**: [docs.valyu.ai](https://docs.valyu.ai)
- **API Reference**: Full parameter documentation above
- **Examples**: Check the [examples/](./examples) directory in this repository
- **Issues**: [Report bugs on GitHub](https://github.com/valyuAI/valyu-rust/issues)
- **Platform**: [platform.valyu.ai](https://platform.valyu.ai)

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

Before submitting a PR, please make sure to:

1. Run `cargo test` to ensure all tests pass
2. Run `cargo fmt` to format your code
3. Run `cargo clippy` to check for common mistakes
4. Add tests for any new functionality

## Feedback

This SDK is in alpha and we value your feedback! Please open an issue on GitHub to:

- Report bugs or issues
- Suggest new features
- Share your use cases
- Ask questions

Your input helps us improve the SDK for everyone.
