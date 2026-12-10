//! Webhook signature verification helpers for the Contents and Monitor APIs.
//!
//! Every function here takes the **raw** request body and returns `false`
//! (never panics) for empty, malformed, non-ASCII or non-UTF-8 input.

use base64::Engine;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use subtle::ConstantTimeEq;

type HmacSha256 = Hmac<Sha256>;

/// Default replay window, in seconds.
const DEFAULT_TOLERANCE_SECONDS: u64 = 300;

/// Options for [`verify_monitor_webhook_signature`].
#[derive(Debug, Clone)]
pub struct MonitorWebhookVerifyOptions<'a> {
    /// Standard Webhooks `webhook-id` header value.
    ///
    /// When set, verifies `v1,<base64>` signatures from `webhook-signature`
    /// over `"<webhook-id>.<timestamp>.<raw body>"`, keyed with the
    /// base64-decoded `webhook_secret` (with or without a `whsec_` prefix).
    /// When `None`, verifies the legacy `X-Valyu-Signature` (`sha256=<hex>`).
    pub webhook_id: Option<&'a str>,

    /// Maximum allowed age or skew of the timestamp in seconds (default: `Some(300)`).
    /// `None` disables the replay window check.
    pub tolerance_seconds: Option<u64>,

    /// Override the current Unix timestamp (seconds), primarily for tests.
    pub now_seconds: Option<i64>,
}

impl Default for MonitorWebhookVerifyOptions<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> MonitorWebhookVerifyOptions<'a> {
    /// Legacy `X-Valyu-Signature` verification with a 300 second replay window.
    pub fn new() -> Self {
        Self {
            webhook_id: None,
            tolerance_seconds: Some(DEFAULT_TOLERANCE_SECONDS),
            now_seconds: None,
        }
    }

    /// Verify Standard Webhooks headers using this `webhook-id` header value.
    pub fn with_webhook_id(mut self, webhook_id: &'a str) -> Self {
        self.webhook_id = Some(webhook_id);
        self
    }

    /// Set the replay window in seconds (`None` disables the check).
    pub fn with_tolerance_seconds(mut self, tolerance: Option<u64>) -> Self {
        self.tolerance_seconds = tolerance;
        self
    }

    /// Override the current Unix timestamp in seconds (for deterministic tests).
    pub fn with_now_seconds(mut self, now: i64) -> Self {
        self.now_seconds = Some(now);
        self
    }
}

/// Verify the signature of a Contents API async completion webhook.
///
/// Computes `sha256=<hex(HMAC-SHA256(secret, "<timestamp>.<payload>"))>` and
/// compares it in constant time. This checks the signature only; use
/// [`verify_monitor_webhook_signature`] for a check that also enforces a
/// replay window.
pub fn verify_contents_webhook_signature(
    payload: impl AsRef<[u8]>,
    signature: impl AsRef<[u8]>,
    timestamp: impl AsRef<[u8]>,
    secret: impl AsRef<[u8]>,
) -> bool {
    let timestamp = timestamp.as_ref();
    let secret = secret.as_ref();
    if parse_timestamp(timestamp).is_none() || secret.is_empty() {
        return false;
    }
    let Ok(mut mac) = HmacSha256::new_from_slice(secret) else {
        return false;
    };
    mac.update(timestamp);
    mac.update(b".");
    mac.update(payload.as_ref());
    let expected = format!("sha256={}", hex::encode(mac.finalize().into_bytes()));
    constant_time_eq(signature.as_ref(), expected.as_bytes())
}

/// Verify the signature of a Monitor webhook.
///
/// Every delivery is signed twice with the monitor's `webhook_secret`; verify either:
///
/// - **Standard Webhooks** (`webhook-id`, `webhook-timestamp`, `webhook-signature`):
///   pass `MonitorWebhookVerifyOptions::new().with_webhook_id(id)`. Checks
///   `v1,<base64>` HMAC-SHA256 over `"<webhook-id>.<timestamp>.<raw body>"`, keyed
///   with the base64-decoded secret. Any one of several space-separated
///   signatures may match.
/// - **Legacy** (`X-Valyu-Signature`, `X-Valyu-Timestamp`): pass
///   `MonitorWebhookVerifyOptions::new()`. Checks `sha256=<hex>` HMAC-SHA256 over
///   `"<timestamp>.<raw body>"`, keyed with the secret's bytes.
///
/// Both reject timestamps outside the replay window (300 seconds by default).
///
/// ```
/// use valyu::{verify_monitor_webhook_signature, MonitorWebhookVerifyOptions};
///
/// fn handle(raw_body: &[u8], id: &str, timestamp: &str, signature: &str, secret: &str) -> bool {
///     let options = MonitorWebhookVerifyOptions::new().with_webhook_id(id);
///     verify_monitor_webhook_signature(raw_body, signature, timestamp, secret, &options)
/// }
/// # assert!(!handle(b"{}", "id", "0", "v1,AAAA", "c2VjcmV0"));
/// ```
pub fn verify_monitor_webhook_signature(
    payload: impl AsRef<[u8]>,
    signature: impl AsRef<[u8]>,
    timestamp: impl AsRef<[u8]>,
    secret: impl AsRef<[u8]>,
    options: &MonitorWebhookVerifyOptions<'_>,
) -> bool {
    let payload = payload.as_ref();
    let signature = signature.as_ref();
    let timestamp = timestamp.as_ref();
    let secret = secret.as_ref();

    let Some(ts_seconds) = parse_timestamp(timestamp) else {
        return false;
    };
    if let Some(tolerance) = options.tolerance_seconds {
        let now = options.now_seconds.unwrap_or_else(unix_now);
        if now.abs_diff(ts_seconds) > tolerance {
            return false;
        }
    }

    let Some(webhook_id) = options.webhook_id else {
        return verify_contents_webhook_signature(payload, signature, timestamp, secret);
    };
    if webhook_id.is_empty() {
        return false;
    }

    let encoded_secret = secret.strip_prefix(b"whsec_").unwrap_or(secret);
    let Ok(key) = base64::engine::general_purpose::STANDARD.decode(encoded_secret) else {
        return false;
    };
    if key.is_empty() {
        return false;
    }
    let Ok(mut mac) = HmacSha256::new_from_slice(&key) else {
        return false;
    };
    mac.update(webhook_id.as_bytes());
    mac.update(b".");
    mac.update(timestamp);
    mac.update(b".");
    mac.update(payload);
    let expected = format!(
        "v1,{}",
        base64::engine::general_purpose::STANDARD.encode(mac.finalize().into_bytes())
    );

    signature
        .split(u8::is_ascii_whitespace)
        .filter(|candidate| !candidate.is_empty())
        .any(|candidate| constant_time_eq(candidate, expected.as_bytes()))
}

/// Parse a Unix timestamp made only of ASCII digits.
fn parse_timestamp(timestamp: &[u8]) -> Option<i64> {
    if timestamp.is_empty() || !timestamp.iter().all(u8::is_ascii_digit) {
        return None;
    }
    std::str::from_utf8(timestamp).ok()?.parse().ok()
}

fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

fn constant_time_eq(given: &[u8], expected: &[u8]) -> bool {
    given.len() == expected.len() && bool::from(given.ct_eq(expected))
}

/// One-line Monitor webhook verifier: pass the raw body, the request headers and
/// the monitor's `webhook_secret`.
///
/// `headers` is any iterator of `(name, value)` pairs whose names are strings
/// and values are bytes or strings: a `HashMap<String, String>`, a
/// `&[(&str, &str)]`, or an `http::HeaderMap` (`req.headers()` in axum, hyper
/// or actix). Names are matched case-insensitively.
///
/// Checks the Standard Webhooks signature (`webhook-id`, `webhook-timestamp`,
/// `webhook-signature`) and, if that is absent or does not verify, the Valyu
/// signature (`X-Valyu-Signature`, `X-Valyu-Timestamp`). A header sent more
/// than once is rejected, except `webhook-signature`, whose values are joined.
/// Returns `false` for anything it cannot verify.
///
/// ```
/// use valyu::verify_monitor_webhook;
///
/// let headers = [("webhook-id", "msg_1"), ("webhook-timestamp", "0"), ("webhook-signature", "v1,AAAA")];
/// assert!(!verify_monitor_webhook(b"{}", headers, "c2VjcmV0"));
/// ```
pub fn verify_monitor_webhook<I, K, V>(
    payload: impl AsRef<[u8]>,
    headers: I,
    secret: impl AsRef<[u8]>,
) -> bool
where
    I: IntoIterator<Item = (K, V)>,
    K: AsRef<str>,
    V: AsRef<[u8]>,
{
    verify_monitor_webhook_with_options(
        payload,
        headers,
        secret,
        &MonitorWebhookVerifyOptions::new(),
    )
}

/// Like [`verify_monitor_webhook`], with a custom replay window or test clock.
/// `options.webhook_id` is ignored: the `webhook-id` header is used.
pub fn verify_monitor_webhook_with_options<I, K, V>(
    payload: impl AsRef<[u8]>,
    headers: I,
    secret: impl AsRef<[u8]>,
    options: &MonitorWebhookVerifyOptions<'_>,
) -> bool
where
    I: IntoIterator<Item = (K, V)>,
    K: AsRef<str>,
    V: AsRef<[u8]>,
{
    let (payload, secret) = (payload.as_ref(), secret.as_ref());
    let mut std_id = HeaderSlot::default();
    let mut std_sig = HeaderSlot::default();
    let mut std_ts = HeaderSlot::default();
    let mut legacy_sig = HeaderSlot::default();
    let mut legacy_ts = HeaderSlot::default();

    for (name, value) in headers {
        let value = value.as_ref();
        match name.as_ref().to_ascii_lowercase().as_str() {
            "webhook-id" => std_id.set(value),
            "webhook-signature" => std_sig.append(value),
            "webhook-timestamp" => std_ts.set(value),
            "x-valyu-signature" => legacy_sig.set(value),
            "x-valyu-timestamp" => legacy_ts.set(value),
            _ => {}
        }
    }

    let std_id = std_id.get().and_then(|id| std::str::from_utf8(id).ok());
    if let (Some(id), Some(sig), Some(ts)) = (std_id, std_sig.get(), std_ts.get()) {
        let opts = MonitorWebhookVerifyOptions {
            webhook_id: Some(id),
            tolerance_seconds: options.tolerance_seconds,
            now_seconds: options.now_seconds,
        };
        if verify_monitor_webhook_signature(payload, sig, ts, secret, &opts) {
            return true;
        }
    }

    if let (Some(sig), Some(ts)) = (legacy_sig.get(), legacy_ts.get()) {
        let opts = MonitorWebhookVerifyOptions {
            webhook_id: None,
            tolerance_seconds: options.tolerance_seconds,
            now_seconds: options.now_seconds,
        };
        return verify_monitor_webhook_signature(payload, sig, ts, secret, &opts);
    }

    false
}

/// One header's value, or nothing when it is missing or was sent more than once.
#[derive(Default)]
struct HeaderSlot {
    value: Option<Vec<u8>>,
    repeated: bool,
}

impl HeaderSlot {
    fn set(&mut self, value: &[u8]) {
        if self.value.is_some() {
            self.repeated = true;
        } else {
            self.value = Some(value.to_vec());
        }
    }

    /// Repeated signature headers are joined: any one of their values may match.
    fn append(&mut self, value: &[u8]) {
        match &mut self.value {
            Some(existing) => {
                existing.push(b' ');
                existing.extend_from_slice(value);
            }
            None => self.value = Some(value.to_vec()),
        }
    }

    fn get(&self) -> Option<&[u8]> {
        if self.repeated {
            None
        } else {
            self.value.as_deref().filter(|v| !v.is_empty())
        }
    }
}
