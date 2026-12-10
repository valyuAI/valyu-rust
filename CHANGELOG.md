# Changelog

All notable changes to this crate are documented here. This project follows
[Semantic Versioning](https://semver.org/); before 1.0, a minor version bump
(0.3 to 0.4) may contain breaking changes.

## [0.4.0]

### Added

- **Monitor API** (`/v1/monitor`): standing queries scored against newly processed
  items, with alerts, optional DeepResearch per match or as a scheduled digest,
  webhooks and match feedback. Covers all 13 routes: `monitor_create`,
  `monitor_list`, `monitor_get`, `monitor_update`, `monitor_delete`,
  `monitor_test_webhook`, `monitor_rotate_webhook_secret`, `monitor_alerts_list`,
  `monitor_alerts_get`, `monitor_feedback_submit`, `monitor_feedback_get`,
  `monitor_feedback_delete` and `monitor_feedback_list`, plus the
  `monitor_pause` and `monitor_resume` shortcuts.
  - Typed `MonitorDigestEvery`, `MonitorMode` and `MonitorAlertStatus`
    enums. Each has an `Other(String)` fallback, so values added by the API later
    deserialize and round-trip unchanged.
  - `MonitorAlert::score` is `Option<f64>` (the API may send `null`), and
    `MonitorAlert::story_id` groups alerts for revised versions of one story.
  - Builders with `with_*` / `clear_*` methods (`clear_*` sends an explicit
    `null` on `PATCH`).
  - A monitor's `digest` and `deep_research` are independent and each `null`
    (off) by default. `with_digest(MonitorDigest)` batches matches on a schedule
    (`MonitorDigest::daily()`, `weekly(days)` and `monthly(days)` presets, with
    `with_at` and `with_timezone`); `with_deep_research(MonitorDeepResearchOptions)`
    turns research on (`MonitorDeepResearchOptions::new()` for the defaults).
    `clear_digest()` and `clear_deep_research()` turn them off. On `Monitor`,
    `digest: Option<MonitorDigest>` (with `next_run_at`) and
    `deep_research: Option<MonitorDeepResearch>` (`mode`, `query`, `settings`)
    are `None` while off.
  - JSON output: `MonitorExtract::new(schema)` with `with_extract` on create and
    update (`clear_extract` turns it off); results are on `MonitorAlert::extracted`.
  - `MonitorWebhookEvent` parses `monitor.alert`, `monitor.digest`,
    `monitor.test` and `monitor.paused` webhook bodies.
    `MonitorWebhookEvent::Paused { monitor_id, paused_reason, paused_at }` is
    sent once when the system pauses a monitor.
  - Monitor is available on every plan until 1 January 2027, billed in credits; from then it needs a subscription plan.
  - Monitors work with every API key, including budget-capped keys; a
    monitor's spend counts against the cap of the key that created it.
    `Monitor::paused_reason` (`MonitorPausedReason`: `SpendCapReached`,
    `InsufficientCredits`, `SubscriptionRequired`, or `Other(String)`) says why the system paused a
    monitor, and is `None` while active or when you paused it. Create and resume
    return `402` with code `spend_cap_reached` or `insufficient_credits` when
    today's charge cannot be paid. From 1 January 2027 an organisation without a
    subscription plan gets `403 subscription_required` (with
    `recovery.upgrade_url`) on create and resume, and its monitors pause with
    `SubscriptionRequired`.
  - Monitor errors are returned as `ValyuError::Problem` with the RFC 9457
    `code`, `hint`, `retryable`, `field_errors`, `recovery` and request id. Its
    message appends the actionable `hint` when the API sends one.
  - `MonitorWebhookTestResponse` reports how your endpoint answered the test
    event in `delivered`, `receiver_status_code` and `receiver_error`.
- **Webhook verification**: `verify_monitor_webhook_signature` checks Standard
  Webhooks signatures (`webhook-id`, `webhook-timestamp`, `webhook-signature`)
  and the legacy `X-Valyu-Signature`, with a configurable replay window
  (`MonitorWebhookVerifyOptions`). `verify_contents_webhook_signature` checks
  Contents async job webhooks. `verify_monitor_webhook(body, headers, secret)`
  verifies from any `(name, value)` header iterator (including `http::HeaderMap`),
  falling back from Standard Webhooks to the Valyu headers. All compare in constant time, accept raw bytes
  (`impl AsRef<[u8]>`), and return `false` instead of panicking on empty,
  malformed or non-UTF-8 input. Tested against the published test vector.
- **DeepResearch Batch API**: `batch_create`, `batch_status`, `batch_add_tasks`,
  `batch_list_tasks`, `batch_cancel`, `batch_list` and `batch_wait`.
- **Datasources API**: `datasources_list` and `datasources_categories`.
- **Workflows API**: `workflows_list`, `workflows_get`, `workflows_versions`,
  `workflows_preview`, `workflows_create`, `workflows_update` and
  `workflows_delete`; DeepResearch tasks can run a workflow with
  `DeepResearchCreateRequest::from_workflow`.
- **Contents async jobs**: `contents_async`, `get_contents_job` and
  `wait_for_contents_job`.
- **DeepResearch**: `Instant` and `Max` modes, human-in-the-loop
  (`hitl`, `deepresearch_respond`), granular `tools`, `alert_email`, cover art,
  brand collections, `research_strategy` / `report_format`, skills,
  `deepresearch_toggle_public` and `deepresearch_get_assets`.
- **Search feedback**: `ValyuClient::feedback` (`POST /v1/feedback`).
- `ValyuClient::from_env` (reads `VALYU_API_KEY`) and automatic retry of `429`
  responses honouring `Retry-After` (`with_max_rate_limit_retries`, default 2).
- Requests send `User-Agent: valyu-rust/<version>` and SDK version headers.
- `Deliverable::new` and `with_*` builders; `DeliverableStatus::Pending`.

### Changed

- **Deliverables reconciled with 0.3.1.** `DeliverableType` and
  `DeliverableStatus` are kept (now `#[non_exhaustive]` with an
  `Other(String)` fallback), as are `Deliverable` and `DeliverableResult`.
  `with_deliverables` now takes any iterator of `impl Into<DeliverableInput>`,
  so the 0.3.1 form `with_deliverables(vec![json!("..."), json!(Deliverable { .. })])`
  still compiles and sends the same body, alongside `&str`, `DeliverableType`
  and `Deliverable` items.
- `ValyuError` is `#[non_exhaustive]`, so future error variants are not breaking.
  New variants: `Problem` (RFC 9457 responses) and `RateLimitWithDetail`.
- DeepResearch requests use the API's documented snake_case field names
  (`output_formats`, `mcp_servers`, `code_execution`, `previous_reports`,
  `webhook_url`, `search.search_type`, `search.included_sources`,
  `mcp_servers[].tool_prefix`, `mcp_servers[].allowed_tools`). 0.3.1 sent
  camelCase names for these fields.
- `repository` now points to <https://github.com/valyuAI/valyu-rust>.

### Breaking changes from 0.3.1

- `DeepResearchCreateRequest`: `input` is renamed to `query` (now
  `Option<String>`, since workflow tasks have no query) and `model` to `mode`.
  `DeepResearchCreateRequest::new(query)` is unchanged.
- `DeepResearchCreateRequest::deliverables` is `Option<Vec<DeliverableInput>>`
  (was `Option<Vec<serde_json::Value>>`). The `with_deliverables` builder
  accepts both forms.
- `ValyuError`, `DeliverableType` and `DeliverableStatus` are
  `#[non_exhaustive]`: exhaustive `match`es need a wildcard arm.
  `DeliverableResult::status` gained `Pending` and `Other(String)`.
- Integer widths: counts and token fields that were `i32` are `i64`
  (`total_characters`, `length`, `characters`, `input_tokens`,
  `output_tokens`, `row_count`, `column_count`); `Deliverable::slides` is `u32`.
- Fields that the API may omit are now optional: `DeliverableResult::created_at`,
  and `DeepResearchImage::{deepresearch_id, title, s3_key, created_at}`.
- Timestamps the API sends as either ISO strings or Unix seconds are
  `serde_json::Value`: `DeepResearchCreateResponse::created_at`,
  `DeepResearchStatusResponse::{created_at, completed_at}` and
  `DeepResearchTaskListItem::created_at`.
- `SearchResult::content` is `Option<serde_json::Value>` (text or structured
  data) and `DeepSearchRequest::response_length` is `Option<ResponseLength>`.
- `DeepResearchMode::Lite` is deprecated and serializes as `"standard"`.

## [0.3.1]

- Deliverables support for DeepResearch (`Deliverable`, `DeliverableType`,
  `DeliverableStatus`, `DeliverableResult`) and `Standard` research mode.
