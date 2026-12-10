//! Monitor API example
//!
//! Creates a monitor that records alerts for new papers matching a standing
//! query, lists its alerts, pauses and resumes it, and verifies a webhook
//! signature with the published test vector.
//!
//! Monitor is available on every plan until 1 January 2027, billed in credits;
//! from then it needs a subscription plan.
//!
//! Run with: cargo run --example monitor

use valyu::{
    verify_monitor_webhook_signature, MonitorAlertStatus, MonitorAlertsListOptions,
    MonitorCreateRequest, MonitorDigest, MonitorFeedbackRequest, MonitorWebhookEvent,
    MonitorWebhookVerifyOptions, ValyuClient, ValyuError,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    verify_webhook_example();

    let client = ValyuClient::from_env()?;

    // 1. Create a monitor. Research is off by default, so matches are recorded
    //    as alerts; the digest batches them into one delivery a day.
    let request = MonitorCreateRequest::new("in vivo CRISPR base editing")
        .with_name("CRISPR delivery")
        .with_sources(["arxiv", "biorxiv", "pubmed"])
        .with_digest(MonitorDigest::daily().with_timezone("Europe/London"));

    let monitor = match client.monitor_create(&request).await {
        Ok(monitor) => monitor,
        Err(ValyuError::Problem(problem)) if problem.code.as_deref() == Some("monitor_exists") => {
            let id = problem
                .recovery
                .as_ref()
                .and_then(|r| r["monitor_id"].as_str())
                .ok_or("monitor_exists without recovery.monitor_id")?;
            println!("Reusing existing monitor {id}");
            client.monitor_get(id).await?
        }
        Err(err) => return Err(err.into()),
    };
    println!(
        "Monitor {} ({:?}) active={} digest={:?} research={}",
        monitor.id,
        monitor.name,
        monitor.active,
        monitor
            .digest
            .as_ref()
            .and_then(|d| d.next_run_at.as_deref()),
        monitor.deep_research.is_some()
    );

    // 2. List recent alerts for this monitor.
    let alerts = client
        .monitor_alerts_list(Some(&MonitorAlertsListOptions {
            monitor_id: Some(monitor.id.clone()),
            limit: Some(10),
            ..Default::default()
        }))
        .await?;
    println!(
        "{} alert(s), more: {}",
        alerts.alerts.len(),
        alerts.has_more
    );
    for alert in &alerts.alerts {
        let title = alert.item.title.as_deref().unwrap_or("(untitled)");
        let score = alert.score.map_or("n/a".to_string(), |s| format!("{s:.2}"));
        println!("  [{}] {score} {title}", alert.status);
        if alert.status == MonitorAlertStatus::Started {
            println!("    research: {:?}", alert.deepresearch_id);
        }
    }

    // 3. Tell the matcher how the first alert did.
    if let Some(alert) = alerts.alerts.first() {
        let feedback = MonitorFeedbackRequest::new(true).with_feedback("Exactly on topic.");
        client.monitor_feedback_submit(&alert.id, &feedback).await?;
    }

    // 4. Pause and resume.
    let paused = client.monitor_pause(&monitor.id).await?;
    println!("Paused: active={}", paused.active);
    let resumed = client.monitor_resume(&monitor.id).await?;
    println!("Resumed: active={}", resumed.active);

    Ok(())
}

/// The made-up example secret from the published webhook test vector.
const TEST_VECTOR_SECRET: &str = "9f2c4e1ab37d58c06e9a1f4b2d7c3e8a5b0f6d1c9e4a7b2f8d3c6e1a0b5f9d47";

/// Verify a delivery exactly as a webhook receiver would, using the published test vector.
fn verify_webhook_example() {
    let webhook_id = "c41d9e02-7f6a-4b8e-a1d3-5e2f9c0b7a64:started";
    let timestamp = "1793187461";
    let signature = "v1,PQn6tlAtsYpTR6f3QuL1LyY0joYFm9FIAl7LHEnwaHo=";
    let raw_body = br#"{"type":"monitor.alert","monitor_id":"8f3c2a10-5b1e-4c3a-9d2e-7a1b6c0d4e11","alert":{"id":"c41d9e02-7f6a-4b8e-a1d3-5e2f9c0b7a64","monitor_id":"8f3c2a10-5b1e-4c3a-9d2e-7a1b6c0d4e11","query":"in vivo CRISPR base editing","item":{"title":"Lipid nanoparticle delivery of adenine base editors in non-human primates","url":"https://arxiv.org/abs/2610.31703"},"score":0.9712,"status":"started","status_reason":null,"deepresearch_id":"94771a01-b6eb-4468-a7fb-0547c4ed0c10","matched_at":"2026-10-28T11:37:00.412+00:00","started_at":"2026-10-28T11:37:36.208+00:00"}}"#;

    // A real receiver keeps the default 300 second replay window; the test
    // vector's timestamp is fixed, so pin "now" to it here.
    let options = MonitorWebhookVerifyOptions::new()
        .with_webhook_id(webhook_id)
        .with_now_seconds(1_793_187_461);
    let valid = verify_monitor_webhook_signature(
        raw_body,
        signature,
        timestamp,
        TEST_VECTOR_SECRET,
        &options,
    );
    println!("Test vector signature valid: {valid}");

    if valid {
        if let Ok(MonitorWebhookEvent::Alert { alert, .. }) =
            serde_json::from_slice::<MonitorWebhookEvent>(raw_body)
        {
            println!("Webhook alert {} is {}\n", alert.id, alert.status);
        }
    }
}
