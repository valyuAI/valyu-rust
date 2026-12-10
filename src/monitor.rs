//! Type definitions for the Valyu Monitor API (`/v1/monitor`).
//!
//! Monitors are standing queries scored against newly processed items from
//! academic sources (`arxiv`, `pubmed`, `biorxiv`, `medrxiv`, `chemrxiv`,
//! `clinicaltrials`, `patents_us`, `patents_eu`). An item that matches is
//! recorded as a [`MonitorAlert`]. A monitor has three independent, optional
//! features, each `null` (off) by default:
//!
//! - `digest` ([`MonitorDigest`]): when you hear about matches. Off, each match
//!   is delivered as it happens; on, matches are batched on a schedule.
//! - `deep_research` ([`MonitorDeepResearchOptions`]): off, matches are alerts
//!   only; on, a DeepResearch task runs per match, or per digest run.
//! - `extract` ([`MonitorExtract`]): structured JSON per match instead of research.

use serde::{Deserialize, Serialize};

string_enum! {
    /// How often a digest runs (`digest.every`).
    pub enum MonitorDigestEvery {
        /// Every day (default).
        Day => "day",
        /// On the weekdays in `days` (1 = Monday to 7 = Sunday).
        Week => "week",
        /// On the days of the month in `days` (1 to 28).
        Month => "month",
    }
}

string_enum! {
    /// DeepResearch mode a monitor's tasks run in (`deep_research.mode`).
    pub enum MonitorMode {
        /// Short cited answer.
        Instant => "instant",
        /// Quick lookups.
        Fast => "fast",
        /// Balanced depth (default).
        Standard => "standard",
        /// Comprehensive analysis.
        Heavy => "heavy",
        /// Deepest research tier.
        Max => "max",
    }
}

string_enum! {
    /// Status of a [`MonitorAlert`].
    pub enum MonitorAlertStatus {
        /// Research was off when the item matched; final.
        AlertOnly => "alert_only",
        /// Waiting for the monitor's next digest run.
        Scheduled => "scheduled",
        /// Research is being started (normally seconds).
        Starting => "starting",
        /// DeepResearch accepted the task; `deepresearch_id` is set. Final.
        Started => "started",
        /// Research could not start; see `status_reason`. Final.
        Failed => "failed",
        /// Deliberately not run; see `status_reason`. Final.
        Skipped => "skipped",
    }
}

string_enum! {
    /// Why the system paused a monitor (`paused_reason`).
    pub enum MonitorPausedReason {
        /// The API key that created the monitor reached its spend cap. Raise the
        /// key's cap, then resume the monitor.
        SpendCapReached => "spend_cap_reached",
        /// The organisation's credit balance cannot pay the monitor's charge. Top
        /// up, then resume the monitor.
        InsufficientCredits => "insufficient_credits",
        /// From 1 January 2027, the organisation has no subscription plan. Subscribe
        /// (`recovery.upgrade_url` on the `403 subscription_required` error), then resume.
        SubscriptionRequired => "subscription_required",
    }
}

fn strings<I, S>(values: I) -> Vec<String>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    values.into_iter().map(Into::into).collect()
}

/// A monitor's digest schedule (`digest`): matches are batched and delivered
/// once per run instead of as each one happens.
///
/// Used both ways: build one for [`MonitorCreateRequest::with_digest`] or
/// [`MonitorUpdateRequest::with_digest`] (unset fields take the server default
/// on create and stay as they are on update), and read it back on
/// [`Monitor::digest`], where `every`, `at` and `timezone` are always filled in.
/// An empty `MonitorDigest::new()` is a daily digest at 09:00 UTC.
///
/// ```
/// use valyu::MonitorDigest;
///
/// let digest = MonitorDigest::weekly([1, 4])
///     .with_at("08:00")
///     .with_timezone("Europe/London");
/// let body = serde_json::to_value(&digest).unwrap();
/// assert_eq!(body["every"], "week");
/// assert_eq!(body["days"], serde_json::json!([1, 4]));
/// assert_eq!(body["at"], "08:00");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct MonitorDigest {
    /// How often it runs. Default [`MonitorDigestEvery::Day`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub every: Option<MonitorDigestEvery>,
    /// Whole hour `HH:00` (24-hour) in `timezone`. Default `"09:00"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// IANA timezone name (e.g. `"Europe/London"`). Default `"UTC"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// Days it runs on: 1 (Monday) to 7 (Sunday) for `week`, 1 to 28 for `month`;
    /// none for `day`. `Some(None)` sends an explicit `null` (the default, `[1]`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days: Option<Option<Vec<u8>>>,
    /// Response only: the next run (UTC, ISO 8601), or `None` while paused.
    /// Request builders drop it, since the API refuses it as input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_run_at: Option<String>,
}

impl MonitorDigest {
    /// An empty schedule: on create, a daily digest at 09:00 UTC; on update, the
    /// digest is turned on (or kept) with its stored schedule.
    pub fn new() -> Self {
        Self::default()
    }

    /// Every day: `{"every": "day"}`.
    pub fn daily() -> Self {
        Self::new().with_every(MonitorDigestEvery::Day)
    }

    /// Every week on `days` (1 = Monday to 7 = Sunday).
    pub fn weekly(days: impl IntoIterator<Item = u8>) -> Self {
        Self::new()
            .with_every(MonitorDigestEvery::Week)
            .with_days(days)
    }

    /// Every month on `days` (1 to 28).
    pub fn monthly(days: impl IntoIterator<Item = u8>) -> Self {
        Self::new()
            .with_every(MonitorDigestEvery::Month)
            .with_days(days)
    }

    /// Set how often it runs.
    pub fn with_every(mut self, every: MonitorDigestEvery) -> Self {
        self.every = Some(every);
        self
    }

    /// Set the hour it runs at (`HH:00`, 24-hour).
    pub fn with_at(mut self, at: impl Into<String>) -> Self {
        self.at = Some(at.into());
        self
    }

    /// Set the timezone `at` is read in (IANA name).
    pub fn with_timezone(mut self, timezone: impl Into<String>) -> Self {
        self.timezone = Some(timezone.into());
        self
    }

    /// Set the days it runs on (`week` or `month` only).
    pub fn with_days(mut self, days: impl IntoIterator<Item = u8>) -> Self {
        self.days = Some(Some(days.into_iter().collect()));
        self
    }

    /// Send `days: null`, restoring the default (`[1]` for `week` or `month`).
    pub fn clear_days(mut self) -> Self {
        self.days = Some(None);
        self
    }

    /// The schedule as request input: `next_run_at` is response only.
    fn into_request(mut self) -> Self {
        self.next_run_at = None;
        self
    }
}

/// DeepResearch settings for a monitor's matches (`deep_research` on create and update).
///
/// Passing any `MonitorDeepResearchOptions` turns research on; an empty
/// `MonitorDeepResearchOptions::new()` turns it on with the defaults. Research
/// starts a DeepResearch task per match, or one per run when the monitor has a
/// [`MonitorDigest`]. On update, only set keys change, except `settings`, which
/// is replaced whole. Use `clear_deep_research()` to turn it off.
///
/// ```
/// use valyu::{MonitorDeepResearchOptions, MonitorMode};
///
/// let research = MonitorDeepResearchOptions::new().with_mode(MonitorMode::Fast);
/// assert_eq!(serde_json::to_value(&research).unwrap(), serde_json::json!({ "mode": "fast" }));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MonitorDeepResearchOptions {
    /// DeepResearch mode. Default [`MonitorMode::Standard`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<MonitorMode>,
    /// Custom research brief (up to 10,000 chars). `Some(None)` resets to the built-in brief.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<Option<String>>,
    /// Passthrough DeepResearch task settings (max 16 KB as JSON; replaced whole on update).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub settings: Option<serde_json::Value>,
}

impl MonitorDeepResearchOptions {
    /// Research on with every field at its default on create; on update, research
    /// is turned on (or kept) with its stored settings.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the DeepResearch mode.
    pub fn with_mode(mut self, mode: MonitorMode) -> Self {
        self.mode = Some(mode);
        self
    }

    /// Set a custom research brief.
    pub fn with_query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(Some(query.into()));
        self
    }

    /// Send `query: null`, restoring the built-in research brief.
    pub fn clear_query(mut self) -> Self {
        self.query = Some(None);
        self
    }

    /// Set passthrough DeepResearch task settings (any `POST /v1/deepresearch/tasks` field
    /// except the reserved `query`, `input`, `mode`, `urls`, `files`, `webhook_url`,
    /// `webhook_events` and `metadata`).
    pub fn with_settings(mut self, settings: serde_json::Value) -> Self {
        self.settings = Some(settings);
        self
    }
}

/// JSON output extraction configuration (`extract`) on a monitor.
///
/// Extracts each matched item into `schema` (available on the alert as `extracted`)
/// instead of running DeepResearch, billed per match. Cannot be combined with
/// `deep_research` or a `digest`.
///
/// ```
/// use serde_json::json;
/// use valyu::{MonitorCreateRequest, MonitorExtract};
///
/// let request = MonitorCreateRequest::new("Phase 3 trials of GLP-1 drugs")
///     .with_sources(["clinicaltrials"])
///     .with_extract(MonitorExtract::new(json!({
///         "type": "object",
///         "properties": {
///             "sponsor": { "type": "string" },
///             "enrollment": { "type": "integer", "nullable": true }
///         }
///     })));
/// assert_eq!(serde_json::to_value(&request).unwrap()["extract"]["schema"]["type"], "object");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorExtract {
    /// JSON Schema with `"type": "object"` or `"array"` at the top (at most 5,000 characters).
    pub schema: serde_json::Value,
}

impl MonitorExtract {
    /// JSON output into `schema`, a JSON Schema with `"type": "object"` or `"array"` at the top.
    pub fn new(schema: serde_json::Value) -> Self {
        Self { schema }
    }
}

/// Request body for creating a monitor (`POST /v1/monitor`).
///
/// ```
/// use valyu::{MonitorCreateRequest, MonitorDeepResearchOptions, MonitorDigest, MonitorMode};
///
/// let request = MonitorCreateRequest::new("in vivo CRISPR base editing")
///     .with_name("CRISPR delivery")
///     .with_sources(["arxiv", "biorxiv"])
///     .with_webhook_url("https://example.com/hooks/valyu")
///     .with_digest(MonitorDigest::daily().with_timezone("Europe/London"))
///     .with_deep_research(MonitorDeepResearchOptions::new().with_mode(MonitorMode::Fast));
/// let body = serde_json::to_value(&request).unwrap();
/// assert_eq!(body["digest"]["every"], "day");
/// assert_eq!(body["deep_research"]["mode"], "fast");
/// ```
#[derive(Debug, Clone, Serialize)]
pub struct MonitorCreateRequest {
    /// What to watch for in plain language (1-2,000 characters).
    pub query: String,
    /// Optional label (1-120 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Pin the monitor to specific sources. `None` watches every offered source,
    /// including ones added later.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<String>>,
    /// `false` creates the monitor paused. Default `true`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// HTTPS webhook URL for signed alert events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<String>,
    /// ISO 8601 timestamp with timezone when the monitor pauses itself (up to 366 days ahead).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pause_at: Option<String>,
    /// Email every match as it happens, or one digest email per run on a monitor
    /// with a `digest` and research off. Refused with both a `digest` and research.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_alerts: Option<bool>,
    /// Organization member account emails receiving alert emails (at most 20).
    /// `None` sends to the monitor owner only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_recipients: Option<Vec<String>>,
    /// Digest schedule. `None` (not sent) or `Some(None)` (`null`, the default):
    /// each match is delivered as it happens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digest: Option<Option<MonitorDigest>>,
    /// DeepResearch on matches. `None` (not sent) or `Some(None)` (`null`, the
    /// default): research off, matches are alerts only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deep_research: Option<Option<MonitorDeepResearchOptions>>,
    /// JSON output: read each match into this schema instead of running research.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extract: Option<MonitorExtract>,
}

impl MonitorCreateRequest {
    /// Create a new monitor request with a query.
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            name: None,
            sources: None,
            active: None,
            webhook_url: None,
            pause_at: None,
            email_alerts: None,
            email_recipients: None,
            digest: None,
            deep_research: None,
            extract: None,
        }
    }

    /// Set the monitor name.
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Pin the monitor to specific sources.
    pub fn with_sources<I, S>(mut self, sources: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.sources = Some(strings(sources));
        self
    }

    /// Set whether the monitor starts active.
    pub fn with_active(mut self, active: bool) -> Self {
        self.active = Some(active);
        self
    }

    /// Set the webhook URL. The create response then carries `webhook_secret` (shown once).
    pub fn with_webhook_url(mut self, url: impl Into<String>) -> Self {
        self.webhook_url = Some(url.into());
        self
    }

    /// Set the automatic pause timestamp (ISO 8601 with timezone).
    pub fn with_pause_at(mut self, pause_at: impl Into<String>) -> Self {
        self.pause_at = Some(pause_at.into());
        self
    }

    /// Enable or disable per-match email alerts.
    pub fn with_email_alerts(mut self, enabled: bool) -> Self {
        self.email_alerts = Some(enabled);
        self
    }

    /// Set alert email recipients (organization member account emails).
    pub fn with_email_recipients<I, S>(mut self, recipients: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.email_recipients = Some(strings(recipients));
        self
    }

    /// Batch matches into a digest on this schedule.
    pub fn with_digest(mut self, digest: MonitorDigest) -> Self {
        self.digest = Some(Some(digest.into_request()));
        self
    }

    /// Send `digest: null`: each match is delivered as it happens. This is the
    /// default on create, so it only makes the choice explicit.
    pub fn clear_digest(mut self) -> Self {
        self.digest = Some(None);
        self
    }

    /// Turn DeepResearch on for matches (`MonitorDeepResearchOptions::new()` for the defaults).
    pub fn with_deep_research(mut self, deep_research: MonitorDeepResearchOptions) -> Self {
        self.deep_research = Some(Some(deep_research));
        self
    }

    /// Send `deep_research: null`: matches are alerts only. This is the default
    /// on create, so it only makes the choice explicit.
    pub fn clear_deep_research(mut self) -> Self {
        self.deep_research = Some(None);
        self
    }

    /// Return structured JSON for each match (`extract`).
    pub fn with_extract(mut self, extract: MonitorExtract) -> Self {
        self.extract = Some(extract);
        self
    }
}

/// Request body for updating a monitor (`PATCH /v1/monitor/{id}`).
///
/// Only fields that are set are sent. For nullable fields, `with_*` sets a value
/// and `clear_*` sends an explicit `null`: `clear_digest()` delivers each match as
/// it happens again, `clear_deep_research()` turns research off. Inside `digest`
/// and `deep_research`, only set keys change, except `settings`, which is
/// replaced whole.
///
/// ```
/// use valyu::MonitorUpdateRequest;
///
/// let request = MonitorUpdateRequest::new().clear_deep_research().with_active(false);
/// let body = serde_json::to_value(&request).unwrap();
/// assert!(body["deep_research"].is_null());
/// assert_eq!(body["active"], false);
/// assert!(body.get("digest").is_none());
/// ```
#[derive(Debug, Clone, Serialize, Default)]
pub struct MonitorUpdateRequest {
    /// Updated standing query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// Updated name (`Some(None)` removes the name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Option<String>>,
    /// Updated pinned sources (`Some(None)` watches all offered sources).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sources: Option<Option<Vec<String>>>,
    /// Pause (`false`) or resume (`true`) the monitor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// Updated webhook URL (a different URL returns a new `webhook_secret`; `Some(None)` removes it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook_url: Option<Option<String>>,
    /// Updated auto-pause timestamp (`Some(None)` removes it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pause_at: Option<Option<String>>,
    /// Enable or disable per-match email alerts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email_alerts: Option<bool>,
    /// Updated alert email recipients (`Some(None)` reverts to the owner only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_recipients: Option<Option<Vec<String>>>,
    /// Updated digest schedule (`Some(None)` delivers each match as it happens).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub digest: Option<Option<MonitorDigest>>,
    /// Updated DeepResearch settings (`Some(None)` turns research off).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deep_research: Option<Option<MonitorDeepResearchOptions>>,
    /// Updated JSON output extraction schema (`Some(None)` removes it).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extract: Option<Option<MonitorExtract>>,
}

impl MonitorUpdateRequest {
    /// An empty update; add at least one field before sending.
    pub fn new() -> Self {
        Self::default()
    }

    /// Change the standing query.
    pub fn with_query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    /// Change the name.
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(Some(name.into()));
        self
    }

    /// Remove the name (`name: null`).
    pub fn clear_name(mut self) -> Self {
        self.name = Some(None);
        self
    }

    /// Pin the monitor to specific sources.
    pub fn with_sources<I, S>(mut self, sources: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.sources = Some(Some(strings(sources)));
        self
    }

    /// Watch every offered source (`sources: null`).
    pub fn clear_sources(mut self) -> Self {
        self.sources = Some(None);
        self
    }

    /// Pause (`false`) or resume (`true`) the monitor.
    pub fn with_active(mut self, active: bool) -> Self {
        self.active = Some(active);
        self
    }

    /// Change the webhook URL. A different URL returns a new `webhook_secret`.
    pub fn with_webhook_url(mut self, url: impl Into<String>) -> Self {
        self.webhook_url = Some(Some(url.into()));
        self
    }

    /// Remove the webhook and its secret (`webhook_url: null`).
    pub fn clear_webhook_url(mut self) -> Self {
        self.webhook_url = Some(None);
        self
    }

    /// Change the automatic pause timestamp (ISO 8601 with timezone).
    pub fn with_pause_at(mut self, pause_at: impl Into<String>) -> Self {
        self.pause_at = Some(Some(pause_at.into()));
        self
    }

    /// Remove the automatic pause (`pause_at: null`).
    pub fn clear_pause_at(mut self) -> Self {
        self.pause_at = Some(None);
        self
    }

    /// Enable or disable per-match email alerts.
    pub fn with_email_alerts(mut self, enabled: bool) -> Self {
        self.email_alerts = Some(enabled);
        self
    }

    /// Replace the alert email recipients.
    pub fn with_email_recipients<I, S>(mut self, recipients: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.email_recipients = Some(Some(strings(recipients)));
        self
    }

    /// Send alert emails to the monitor owner only (`email_recipients: null`).
    pub fn clear_email_recipients(mut self) -> Self {
        self.email_recipients = Some(None);
        self
    }

    /// Turn the digest on, or change its schedule (only set keys change).
    pub fn with_digest(mut self, digest: MonitorDigest) -> Self {
        self.digest = Some(Some(digest.into_request()));
        self
    }

    /// Turn the digest off (`digest: null`): each match is delivered as it happens.
    pub fn clear_digest(mut self) -> Self {
        self.digest = Some(None);
        self
    }

    /// Turn DeepResearch on, or change its settings (only set keys change, except
    /// `settings`, which is replaced whole).
    pub fn with_deep_research(mut self, deep_research: MonitorDeepResearchOptions) -> Self {
        self.deep_research = Some(Some(deep_research));
        self
    }

    /// Turn DeepResearch off (`deep_research: null`). The stored mode, brief and
    /// settings are kept and come back when research is turned on again.
    pub fn clear_deep_research(mut self) -> Self {
        self.deep_research = Some(None);
        self
    }

    /// Set or replace the JSON output schema (`extract`).
    pub fn with_extract(mut self, extract: MonitorExtract) -> Self {
        self.extract = Some(Some(extract));
        self
    }

    /// Turn JSON output off (`extract: null`).
    pub fn clear_extract(mut self) -> Self {
        self.extract = Some(None);
        self
    }
}

/// DeepResearch settings returned on a [`Monitor`] while research is on.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitorDeepResearch {
    /// DeepResearch mode.
    pub mode: MonitorMode,
    /// Custom research brief, or `None` for the built-in brief.
    pub query: Option<String>,
    /// Passthrough DeepResearch task settings.
    #[serde(default)]
    pub settings: serde_json::Value,
}

/// A monitor's daily charge for the sources it watches. JSON output is charged on
/// top, per match.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitorPricing {
    /// Credits per UTC day while active.
    pub daily_credits: u32,
}

/// A monitor returned by the Monitor API.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Monitor {
    /// Monitor UUID.
    pub id: String,
    /// Optional monitor label.
    pub name: Option<String>,
    /// Standing query text.
    pub query: String,
    /// Pinned sources, or `None` when watching all sources.
    pub sources: Option<Vec<String>>,
    /// Whether the monitor is active.
    pub active: bool,
    /// Configured webhook URL, if any.
    pub webhook_url: Option<String>,
    /// Scheduled auto-pause timestamp, if any.
    pub pause_at: Option<String>,
    /// Why the system paused the monitor, or `None` while it is active and when you
    /// paused it yourself (`active: false` or `pause_at`).
    #[serde(default)]
    pub paused_reason: Option<MonitorPausedReason>,
    /// Whether per-match email alerts are enabled.
    pub email_alerts: Option<bool>,
    /// Member emails receiving alert emails, or `None` for the owner only.
    pub email_recipients: Option<Vec<String>>,
    /// Digest schedule, or `None` when each match is delivered as it happens.
    pub digest: Option<MonitorDigest>,
    /// DeepResearch settings, or `None` when research is off (matches are alerts only).
    pub deep_research: Option<MonitorDeepResearch>,
    /// JSON output extraction schema, if configured.
    pub extract: Option<MonitorExtract>,
    /// What the monitor is charged per UTC day while active.
    #[serde(default)]
    pub pricing: Option<MonitorPricing>,
    /// Webhook signing secret. Returned only by create with a `webhook_url`, an update
    /// that changes `webhook_url`, and webhook secret rotation. Store it then.
    pub webhook_secret: Option<String>,
    /// ISO 8601 creation timestamp.
    pub created_at: String,
    /// ISO 8601 last update timestamp.
    pub updated_at: String,
    /// Response fields this version of the SDK does not name yet, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Query options for `GET /v1/monitor`.
#[derive(Debug, Clone, Default)]
pub struct MonitorListOptions {
    /// 1-100 (default: 50).
    pub limit: Option<u32>,
    /// 0-10,000 (default: 0).
    pub offset: Option<u32>,
}

/// Response from `GET /v1/monitor`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitorListResponse {
    /// Page of monitors, newest first.
    pub monitors: Vec<Monitor>,
    /// Whether more monitors exist past `offset + limit`.
    pub has_more: bool,
}

/// Response from `DELETE /v1/monitor/{id}`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitorDeleteResponse {
    /// Deleted monitor UUID.
    pub id: String,
    /// Whether the monitor was deleted.
    pub deleted: bool,
}

/// Response from `POST /v1/monitor/{id}/webhook/test`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitorWebhookTestResponse {
    /// `true` when the receiver answered with a 2xx status.
    pub delivered: bool,
    /// HTTP status your receiver answered with, or `None` if it was unreachable.
    #[serde(rename = "status_code")]
    pub receiver_status_code: Option<u16>,
    /// Why delivery to your receiver failed (e.g. `"http 500"`), or `None` on success.
    #[serde(rename = "error")]
    pub receiver_error: Option<String>,
}

/// Item metadata on a [`MonitorAlert`].
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitorAlertItem {
    /// Item title.
    pub title: Option<String>,
    /// Public URL, if available.
    pub url: Option<String>,
    /// Authors list (`[]` when unknown).
    #[serde(default)]
    pub authors: Vec<String>,
    /// Publication date or date-time.
    pub published_at: Option<String>,
    /// DOI, if applicable.
    pub doi: Option<String>,
    /// Source corpus (e.g. `"arxiv"`, `"pubmed"`).
    pub source: Option<String>,
    /// Categories/tags (`[]` when unknown).
    #[serde(default)]
    pub categories: Vec<String>,
    /// Journal name, if applicable.
    pub journal: Option<String>,
    /// Response fields this version of the SDK does not name yet, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// One tracked field that changed since the trial's previous registry revision.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitorClinicalTrialChange {
    /// The field that changed, e.g. `"overall_status"`.
    pub field: String,
    /// The previous value.
    #[serde(default)]
    pub from: serde_json::Value,
    /// The new value.
    #[serde(default)]
    pub to: serde_json::Value,
}

/// Structured facts of a `clinicaltrials` alert. One alert is one registry
/// revision (a new registration or an update), so a study can alert more than once.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct MonitorClinicalTrial {
    /// ClinicalTrials.gov id, e.g. `"NCT05556512"`.
    pub nct_id: Option<String>,
    /// `true` for a new registration, `false` for an update.
    pub is_new: Option<bool>,
    /// e.g. `"RECRUITING"`, `"COMPLETED"`.
    pub overall_status: Option<String>,
    /// `[]` when unknown.
    pub phases: Vec<String>,
    /// e.g. `"INTERVENTIONAL"`.
    pub study_type: Option<String>,
    /// Planned or actual enrollment.
    pub enrollment: Option<i64>,
    /// Lead sponsor.
    pub sponsor: Option<String>,
    /// First posted (ISO date).
    pub first_post_date: Option<String>,
    /// Primary completion (ISO date).
    pub primary_completion_date: Option<String>,
    /// Study completion (ISO date).
    pub completion_date: Option<String>,
    /// When results were first posted (ISO date).
    pub results_first_post_date: Option<String>,
    /// Whether results are posted.
    pub has_results: Option<bool>,
    /// What changed since the previous revision: `Some([])` for a new registration
    /// or routine edit, `None` when no earlier revision was stored yet.
    pub changes: Option<Vec<MonitorClinicalTrialChange>>,
}

/// Structured facts of a `patents_us` / `patents_eu` alert.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct MonitorPatent {
    /// `US:<number>` or `EP:<number>`.
    pub patent_uid: Option<String>,
    /// Publication number.
    pub patent_number: Option<String>,
    /// B1/B2 a grant, A1/A2 an application.
    pub kind_code: Option<String>,
    /// Assignee.
    pub assignee: Option<String>,
    /// Filing date (ISO date).
    pub filing_date: Option<String>,
    /// IPC classification.
    pub ipc: Option<String>,
}

/// Feedback entry for a monitor alert.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitorFeedback {
    /// Alert UUID.
    pub alert_id: String,
    /// Alert item title.
    pub item_title: Option<String>,
    /// `true`: good match; `false`: should not have matched.
    pub is_match: bool,
    /// Feedback comment text.
    #[serde(default)]
    pub feedback: Option<String>,
    /// ISO 8601 creation timestamp.
    pub created_at: String,
}

/// An alert recorded when a newly processed item matched a monitor.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitorAlert {
    /// Alert UUID.
    pub id: String,
    /// Monitor UUID (`None` once the monitor is deleted).
    pub monitor_id: Option<String>,
    /// Monitor name at the time of matching.
    #[serde(default)]
    pub monitor_name: Option<String>,
    /// Monitor query at the time of matching.
    pub query: String,
    /// Story the item belongs to across its versions, for sources that revise one
    /// story under one id. `None` for every other source.
    #[serde(default)]
    pub story_id: Option<String>,
    /// Matched item metadata.
    pub item: MonitorAlertItem,
    /// Match probability (0.0-1.0), or `None` when the API sends `null`.
    #[serde(default)]
    pub score: Option<f64>,
    /// Alert status.
    pub status: MonitorAlertStatus,
    /// Reason when `status` is `failed` or `skipped`.
    #[serde(default)]
    pub status_reason: Option<String>,
    /// DeepResearch task ID once research has started.
    #[serde(default)]
    pub deepresearch_id: Option<String>,
    /// For JSON output monitors: the item extracted into the monitor's schema (`None` until read).
    pub extracted: Option<serde_json::Value>,
    /// `clinicaltrials` alerts only: the trial's structured facts.
    #[serde(default)]
    pub clinical_trial: Option<MonitorClinicalTrial>,
    /// `patents_us` / `patents_eu` alerts only: the patent's structured facts.
    #[serde(default)]
    pub patent: Option<MonitorPatent>,
    /// ISO 8601 timestamp when the item matched.
    pub matched_at: String,
    /// ISO 8601 timestamp when research started.
    #[serde(default)]
    pub started_at: Option<String>,
    /// Feedback given on this alert, if any.
    #[serde(default)]
    pub feedback: Option<MonitorFeedback>,
    /// Response fields this version of the SDK does not name yet, kept as JSON.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

/// Query options for `GET /v1/monitor/alerts`.
#[derive(Debug, Clone, Default)]
pub struct MonitorAlertsListOptions {
    /// Filter to alerts for a single monitor UUID.
    pub monitor_id: Option<String>,
    /// Filter by alert status.
    pub status: Option<MonitorAlertStatus>,
    /// Inclusive lower bound on `matched_at` (ISO 8601 date or date-time).
    pub since: Option<String>,
    /// Exclusive upper bound on `matched_at` (must be after `since`).
    pub until: Option<String>,
    /// 1-100 (default: 50).
    pub limit: Option<u32>,
    /// 0-100,000 (default: 0).
    pub offset: Option<u32>,
}

/// Response from `GET /v1/monitor/alerts`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitorAlertsListResponse {
    /// Page of alerts, newest first.
    pub alerts: Vec<MonitorAlert>,
    /// Whether more alerts exist.
    pub has_more: bool,
}

/// Request body for `POST /v1/monitor/alerts/{id}/feedback`.
#[derive(Debug, Clone, Serialize)]
pub struct MonitorFeedbackRequest {
    /// `true`: good match; `false`: should not have matched.
    pub is_match: bool,
    /// Optional explanation (up to 1,000 characters).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback: Option<String>,
}

impl MonitorFeedbackRequest {
    /// Create a feedback request with `is_match`.
    pub fn new(is_match: bool) -> Self {
        Self {
            is_match,
            feedback: None,
        }
    }

    /// Attach a text explanation.
    pub fn with_feedback(mut self, feedback: impl Into<String>) -> Self {
        self.feedback = Some(feedback.into());
        self
    }
}

/// Response from `DELETE /v1/monitor/alerts/{id}/feedback`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitorFeedbackDeleteResponse {
    /// Alert UUID.
    pub alert_id: String,
    /// Whether there was a feedback entry to delete.
    pub deleted: bool,
}

/// Response from `GET /v1/monitor/{id}/feedback`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitorFeedbackListResponse {
    /// Feedback entries for the monitor, newest first.
    pub feedback: Vec<MonitorFeedback>,
    /// Whether more entries exist.
    pub has_more: bool,
}

/// A parsed Monitor webhook body.
///
/// Verify the signature over the **raw** body with
/// [`verify_monitor_webhook_signature`](crate::verify_monitor_webhook_signature)
/// before parsing. Event types this SDK version does not know parse as
/// [`MonitorWebhookEvent::Unknown`].
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type")]
#[non_exhaustive]
pub enum MonitorWebhookEvent {
    /// `monitor.alert`: an alert was recorded or reached a final status.
    #[serde(rename = "monitor.alert")]
    Alert {
        /// Monitor UUID.
        monitor_id: String,
        /// The alert, read when the event was sent.
        alert: Box<MonitorAlert>,
    },
    /// `monitor.digest`: a digest ran (a research task started, or the alerts
    /// were batched when research is off).
    #[serde(rename = "monitor.digest")]
    Digest {
        /// Monitor UUID.
        monitor_id: String,
        /// DeepResearch task covering every alert below, or `None` for the digest
        /// of a monitor with research off.
        #[serde(default)]
        deepresearch_id: Option<String>,
        /// Alerts in the digest, best score first.
        alerts: Vec<MonitorAlert>,
    },
    /// `monitor.test`: sent by `POST /v1/monitor/{id}/webhook/test`.
    #[serde(rename = "monitor.test")]
    Test {
        /// Monitor UUID.
        monitor_id: String,
        /// ISO 8601 send time.
        sent_at: String,
    },
    /// `monitor.paused`: the system paused the monitor because the creating key's
    /// spend cap or the organisation's balance cannot pay its charge, or (from 1 January
    /// 2027) the organisation has no subscription plan. Sent once per pause.
    #[serde(rename = "monitor.paused")]
    Paused {
        /// Monitor UUID.
        monitor_id: String,
        /// Why the monitor was paused.
        paused_reason: MonitorPausedReason,
        /// ISO 8601 pause time.
        paused_at: String,
    },
    /// An event type this SDK version does not know.
    #[serde(other)]
    Unknown,
}
