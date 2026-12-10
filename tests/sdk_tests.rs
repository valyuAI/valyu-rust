//! End-to-end mock HTTP tests for all Valyu Rust SDK endpoints and webhook helpers.

use serde_json::json;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use valyu::{
    verify_contents_webhook_signature, verify_monitor_webhook_signature,
    verify_monitor_webhook_with_options, BatchStatus, BatchTaskInput, BatchWaitOptions,
    ContentsJobStatus, ContentsJobWaitOptions, ContentsRequest, CreateBatchRequest,
    DeepResearchCreateRequest, DeepResearchMode, DeepResearchStatus, DeepResearchStatusResponse,
    DeepSearchRequest, Deliverable, DeliverableStatus, DeliverableType, FeedbackSentiment,
    HistoricalCacheStrict, ListBatchTasksOptions, MonitorAlert, MonitorAlertStatus,
    MonitorAlertsListOptions, MonitorCreateRequest, MonitorDeepResearchOptions, MonitorDigest,
    MonitorDigestEvery, MonitorExtract, MonitorFeedbackRequest, MonitorListOptions, MonitorMode,
    MonitorPausedReason, MonitorUpdateRequest, MonitorWebhookEvent, MonitorWebhookVerifyOptions,
    ProblemDetail, ValyuClient, ValyuError, WorkflowCreateRequest, WorkflowPreviewRequest,
    WorkflowUpdateRequest, WorkflowVersionInput, WorkflowsListOptions,
};

#[derive(Debug, Clone)]
struct RecordedRequest {
    method: String,
    target: String,
    headers: Vec<(String, String)>,
    body: String,
}

#[derive(Debug, Clone)]
struct MockResponse {
    status: u16,
    content_type: String,
    extra_headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl MockResponse {
    fn json(status: u16, value: serde_json::Value) -> Self {
        Self {
            status,
            content_type: "application/json".to_string(),
            extra_headers: vec![],
            body: serde_json::to_vec(&value).unwrap(),
        }
    }

    fn bytes(status: u16, content_type: &str, body: Vec<u8>) -> Self {
        Self {
            status,
            content_type: content_type.to_string(),
            extra_headers: vec![],
            body,
        }
    }

    fn with_header(mut self, name: &str, value: &str) -> Self {
        self.extra_headers
            .push((name.to_string(), value.to_string()));
        self
    }
}

async fn start_mock_server(
    responses: Vec<MockResponse>,
) -> (String, Arc<Mutex<Vec<RecordedRequest>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let queue = Arc::new(Mutex::new(VecDeque::from(responses)));
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let recorded_clone = recorded.clone();

    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            let mut header_end = None;
            let mut content_length = 0usize;

            while let Ok(n) = socket.read(&mut chunk).await {
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..n]);
                if header_end.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        header_end = Some(pos + 4);
                        let head = String::from_utf8_lossy(&buf[..pos]);
                        for line in head.lines().skip(1) {
                            if let Some((k, v)) = line.split_once(':') {
                                if k.eq_ignore_ascii_case("content-length") {
                                    content_length = v.trim().parse().unwrap_or(0);
                                }
                            }
                        }
                    }
                }
                if let Some(end) = header_end {
                    if buf.len() >= end + content_length {
                        break;
                    }
                }
            }

            let Some(end) = header_end else { continue };
            let head = String::from_utf8_lossy(&buf[..end - 4]);
            let mut lines = head.lines();
            let first = lines.next().unwrap_or("");
            let mut parts = first.split_whitespace();
            let method = parts.next().unwrap_or("").to_string();
            let target = parts.next().unwrap_or("").to_string();
            let headers: Vec<(String, String)> = lines
                .filter_map(|l| l.split_once(':'))
                .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
                .collect();
            let body = String::from_utf8_lossy(&buf[end..end + content_length]).to_string();

            recorded_clone.lock().unwrap().push(RecordedRequest {
                method,
                target,
                headers,
                body,
            });

            let resp = queue.lock().unwrap().pop_front().unwrap_or_else(|| {
                MockResponse::json(500, json!({ "error": "no mock response queued" }))
            });

            let mut raw = format!(
                "HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n",
                resp.status,
                resp.content_type,
                resp.body.len()
            );
            for (k, v) in &resp.extra_headers {
                raw.push_str(&format!("{k}: {v}\r\n"));
            }
            raw.push_str("\r\n");
            let _ = socket.write_all(raw.as_bytes()).await;
            let _ = socket.write_all(&resp.body).await;
            let _ = socket.shutdown().await;
        }
    });

    (format!("http://{addr}/v1"), recorded)
}

#[tokio::test]
async fn test_search_endpoint_headers_and_429_retry() {
    let (base_url, recorded) = start_mock_server(vec![
        MockResponse::json(429, json!({ "error": "rate_limited", "retry_after": 0 }))
            .with_header("Retry-After", "0"),
        MockResponse::json(
            200,
            json!({
                "success": true,
                "tx_id": "tx_123",
                "query": "CRISPR",
                "results": [{
                    "title": "Structured item",
                    "url": "https://example.com",
                    "content": { "key": "value" },
                    "abstract": "Short abstract"
                }],
                "warnings": [{ "type": "plan_skip", "message": "Dataset skipped" }]
            }),
        ),
    ])
    .await;

    let client = ValyuClient::with_base_url("val_test_key", &base_url);
    let req = DeepSearchRequest::new("CRISPR")
        .with_max_results(5)
        .with_historical_cache(true)
        .with_historical_cache_strict(HistoricalCacheStrict::Only)
        .with_instructions("peer reviewed only");

    let resp = client.deep_search(&req).await.unwrap();
    assert!(resp.success);
    assert_eq!(resp.tx_id.as_deref(), Some("tx_123"));
    assert_eq!(resp.warnings.as_ref().unwrap().len(), 1);
    assert_eq!(
        resp.results.as_ref().unwrap()[0].abstract_text.as_deref(),
        Some("Short abstract")
    );

    let reqs = recorded.lock().unwrap();
    assert_eq!(reqs.len(), 2);
    assert_eq!(reqs[0].method, "POST");
    assert_eq!(reqs[0].target, "/v1/search");
    assert!(reqs[0]
        .headers
        .iter()
        .any(|(k, v)| k == "x-api-key" && v == "val_test_key"));
    assert!(reqs[0]
        .headers
        .iter()
        .any(|(k, v)| k == "x-valyu-sdk" && v == "valyu-rust"));
    let body: serde_json::Value = serde_json::from_str(&reqs[0].body).unwrap();
    assert_eq!(body["historical_cache_strict"], "only");
    assert_eq!(body["instructions"], "peer reviewed only");
}

#[tokio::test]
async fn test_search_feedback() {
    let (base_url, recorded) =
        start_mock_server(vec![MockResponse::json(200, json!({ "success": true }))]).await;
    let client = ValyuClient::with_base_url("val_test", &base_url);

    let resp = client
        .feedback(
            "tx_1",
            Some("great".into()),
            Some(FeedbackSentiment::VeryGood),
        )
        .await
        .unwrap();
    assert!(resp.success);

    let reqs = recorded.lock().unwrap();
    assert_eq!(reqs[0].target, "/v1/feedback");
    let body: serde_json::Value = serde_json::from_str(&reqs[0].body).unwrap();
    assert_eq!(body["sentiment"], "very good");
}

#[tokio::test]
async fn test_contents_sync_and_async_jobs() {
    let (base_url, recorded) = start_mock_server(vec![
        MockResponse::json(
            202,
            json!({
                "jobId": "job_1",
                "status": "pending",
                "urlsTotal": 2,
                "txId": "tx_job_1"
            }),
        ),
        MockResponse::json(
            200,
            json!({
                "jobId": "job_1",
                "status": "completed",
                "urlsTotal": 2,
                "urlsProcessed": 2,
                "urlsFailed": 0,
                "createdAt": 1000,
                "updatedAt": 2000,
                "results": [{
                    "status": "success",
                    "url": "https://example.com",
                    "final_url": "https://www.example.com/",
                    "http_status": 200,
                    "cache_state": "hit"
                }]
            }),
        ),
    ])
    .await;

    let client = ValyuClient::with_base_url("val_test", &base_url);
    let req = ContentsRequest::new(vec!["https://example.com".into()]).with_max_age(3600);
    let created = client.contents_async(&req).await.unwrap();
    assert_eq!(created.job_id, "job_1");
    assert_eq!(created.status, ContentsJobStatus::Pending);

    let done = client
        .wait_for_contents_job(
            "job_1",
            Some(&ContentsJobWaitOptions {
                poll_interval_secs: 0,
                max_wait_secs: 5,
            }),
        )
        .await
        .unwrap();
    assert_eq!(done.status, ContentsJobStatus::Completed);
    assert_eq!(
        done.results.as_ref().unwrap()[0].final_url.as_deref(),
        Some("https://www.example.com/")
    );

    let reqs = recorded.lock().unwrap();
    let create_body: serde_json::Value = serde_json::from_str(&reqs[0].body).unwrap();
    assert_eq!(create_body["async"], true);
    assert_eq!(create_body["max_age"], 3600);
    assert_eq!(reqs[1].target, "/v1/contents/jobs/job_1");
}

#[tokio::test]
async fn test_deepresearch_new_endpoints() {
    let (base_url, recorded) = start_mock_server(vec![
        MockResponse::json(
            200,
            json!({
                "deepresearch_id": "dr_1",
                "status": "queued",
                "research_mode": "instant"
            }),
        ),
        MockResponse::json(200, json!({ "deepresearch_id": "dr_1", "public": true })),
        MockResponse::json(
            200,
            json!({ "deepresearch_id": "dr_1", "status": "running" }),
        ),
        MockResponse::bytes(200, "image/png", vec![0x89, 0x50, 0x4E, 0x47]),
    ])
    .await;

    let client = ValyuClient::with_base_url("val_test", &base_url);

    let created = client
        .deepresearch_create(
            &DeepResearchCreateRequest::from_workflow("equity-memo")
                .with_mode(DeepResearchMode::Instant)
                .with_workflow_params(json!({ "ticker": "NVDA" })),
        )
        .await
        .unwrap();
    assert_eq!(created.deepresearch_id.as_deref(), Some("dr_1"));
    assert_eq!(created.mode, Some(DeepResearchMode::Instant));

    let pub_resp = client
        .deepresearch_toggle_public("dr_1", true)
        .await
        .unwrap();
    assert_eq!(pub_resp.public, Some(true));

    let hitl_resp = client
        .deepresearch_respond("dr_1", "int_1", json!({ "approved": true }))
        .await
        .unwrap();
    assert_eq!(hitl_resp.status.as_deref(), Some("running"));

    let asset = client
        .deepresearch_get_assets("dr_1", "img_1", Some("tok_abc"))
        .await
        .unwrap();
    assert_eq!(asset.content_type, "image/png");
    assert_eq!(asset.data, vec![0x89, 0x50, 0x4E, 0x47]);

    let reqs = recorded.lock().unwrap();
    assert_eq!(reqs[0].target, "/v1/deepresearch/tasks");
    let body0: serde_json::Value = serde_json::from_str(&reqs[0].body).unwrap();
    assert_eq!(body0["workflow_id"], "equity-memo");
    assert_eq!(body0["mode"], "instant");
    assert_eq!(reqs[1].target, "/v1/deepresearch/tasks/dr_1/public");
    assert_eq!(reqs[2].target, "/v1/deepresearch/tasks/dr_1/respond");
    assert_eq!(
        reqs[3].target,
        "/v1/deepresearch/tasks/dr_1/assets/img_1?token=tok_abc"
    );
    assert!(!reqs[3].headers.iter().any(|(k, _)| k == "x-api-key"));
}

#[tokio::test]
async fn test_batch_lifecycle() {
    let (base_url, recorded) = start_mock_server(vec![
        MockResponse::json(200, json!({ "batch_id": "b_1", "status": "open" })),
        MockResponse::json(200, json!({ "batch_id": "b_1", "added": 1, "tasks": [{ "deepresearch_id": "dr_1", "status": "queued" }] })),
        MockResponse::json(200, json!({ "batch": { "batch_id": "b_1", "status": "completed" } })),
        MockResponse::json(200, json!({ "batch_id": "b_1", "tasks": [], "pagination": { "count": 0, "has_more": false } })),
        MockResponse::json(200, json!({ "batches": [] })),
        MockResponse::json(200, json!({ "batch_id": "b_1", "status": "cancelled", "cancelled_count": 0 })),
    ])
    .await;

    let client = ValyuClient::with_base_url("val_test", &base_url);
    let created = client
        .batch_create(
            &CreateBatchRequest::new()
                .with_name("Q4")
                .with_mode(DeepResearchMode::Fast),
        )
        .await
        .unwrap();
    assert_eq!(created.batch_id.as_deref(), Some("b_1"));

    let added = client
        .batch_add_tasks("b_1", &[BatchTaskInput::new("Analyze AAPL").with_id("t1")])
        .await
        .unwrap();
    assert_eq!(added.added, Some(1));

    let done = client
        .batch_wait(
            "b_1",
            Some(&BatchWaitOptions {
                poll_interval_secs: 0,
                max_wait_secs: 5,
            }),
        )
        .await
        .unwrap();
    assert_eq!(done.status, BatchStatus::Completed);

    let tasks = client
        .batch_list_tasks(
            "b_1",
            Some(&ListBatchTasksOptions {
                status: Some(DeepResearchStatus::Completed),
                limit: Some(10),
                last_key: None,
                include_output: Some(true),
            }),
        )
        .await
        .unwrap();
    assert!(tasks.success);

    let batches = client.batch_list(Some(5)).await.unwrap();
    assert!(batches.success);

    let cancelled = client.batch_cancel("b_1").await.unwrap();
    assert_eq!(cancelled.status, Some(BatchStatus::Cancelled));

    let reqs = recorded.lock().unwrap();
    assert_eq!(
        reqs[3].target,
        "/v1/deepresearch/batches/b_1/tasks?status=completed&limit=10&include_output=true"
    );
    assert_eq!(reqs[4].target, "/v1/deepresearch/batches?limit=5");
}

#[tokio::test]
async fn test_datasources_and_workflows() {
    let (base_url, recorded) = start_mock_server(vec![
        MockResponse::json(200, json!({ "datasources": [{ "id": "valyu/valyu-arxiv", "name": "arXiv", "description": "Papers", "category": "research", "type": "paper" }] })),
        MockResponse::json(200, json!({ "categories": [{ "id": "research", "name": "Research", "description": "Academic", "dataset_count": 5 }] })),
        MockResponse::json(200, json!({ "workflows": [{ "slug": "due-diligence", "title": "DD" }], "total": 1 })),
        MockResponse::json(200, json!({ "slug": "due-diligence", "version": 2, "title": "DD" })),
        MockResponse::json(200, json!({ "slug": "due-diligence", "versions": [{ "version": 1 }, { "version": 2, "is_current": true }] })),
        MockResponse::json(200, json!({ "workflow": { "slug": "due-diligence", "version": 2 }, "resolved": { "input": "Analyze Acme" } })),
        MockResponse::json(201, json!({ "slug": "my-wf", "title": "My WF" })),
        MockResponse::json(200, json!({ "slug": "my-wf", "title": "My WF v2" })),
        MockResponse::json(200, json!({ "slug": "my-wf", "deleted_at": "2026-12-07T00:00:00Z" })),
    ])
    .await;

    let client = ValyuClient::with_base_url("val_test", &base_url);

    let ds = client.datasources_list(Some("research")).await.unwrap();
    assert_eq!(ds.datasources.as_ref().unwrap()[0].id, "valyu/valyu-arxiv");

    let cats = client.datasources_categories().await.unwrap();
    assert_eq!(cats.categories.as_ref().unwrap()[0].dataset_count, 5);

    let wfs = client
        .workflows_list(Some(&WorkflowsListOptions {
            scope: Some("all".into()),
            tags: Some(vec!["finance".into(), "filings".into()]),
            expand: Some(true),
            ..Default::default()
        }))
        .await
        .unwrap();
    assert_eq!(wfs.workflows.len(), 1);

    let wf = client
        .workflows_get("due-diligence", Some(2))
        .await
        .unwrap();
    assert_eq!(wf.version, Some(2));

    let vers = client.workflows_versions("due-diligence").await.unwrap();
    assert_eq!(vers.versions.len(), 2);

    let prev = client
        .workflows_preview(
            "due-diligence",
            &WorkflowPreviewRequest {
                workflow_params: Some(json!({ "company": "Acme" })),
                workflow_version: Some(2),
            },
        )
        .await
        .unwrap();
    assert_eq!(
        prev.resolved.as_ref().unwrap().input.as_deref(),
        Some("Analyze Acme")
    );

    let created = client
        .workflows_create(&WorkflowCreateRequest {
            slug: "my-wf".into(),
            title: "My WF".into(),
            version: WorkflowVersionInput {
                prompt: "Analyze {company}".into(),
                strategy: "Use filings".into(),
                report_format: "Markdown".into(),
                variables: None,
                deliverables: None,
                tools: None,
                recommended_mode: None,
                estimated_time: None,
                changelog: None,
            },
            subtitle: None,
            description: None,
            vertical: None,
            tags: None,
            icon: None,
        })
        .await
        .unwrap();
    assert_eq!(created.slug, "my-wf");

    let updated = client
        .workflows_update(
            "my-wf",
            &WorkflowUpdateRequest {
                title: Some("My WF v2".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.title.as_deref(), Some("My WF v2"));

    let deleted = client.workflows_delete("my-wf").await.unwrap();
    assert_eq!(deleted.slug.as_deref(), Some("my-wf"));

    let reqs = recorded.lock().unwrap();
    assert_eq!(reqs[0].target, "/v1/datasources?category=research");
    assert_eq!(reqs[1].target, "/v1/datasources/categories");
    assert_eq!(
        reqs[2].target,
        "/v1/workflows?scope=all&tags=finance%2Cfilings&expand=true"
    );
    assert_eq!(reqs[3].target, "/v1/workflows/due-diligence?version=2");
}

const MONITOR_ID: &str = "8f3c2a10-5b1e-4c3a-9d2e-7a1b6c0d4e11";
const ALERT_ID: &str = "c41d9e02-7f6a-4b8e-a1d3-5e2f9c0b7a64";

fn monitor_json() -> serde_json::Value {
    json!({
        "id": MONITOR_ID,
        "name": "CRISPR delivery",
        "query": "in vivo CRISPR base editing",
        "sources": ["arxiv", "pubmed", "patents_us"],
        "active": true,
        "webhook_url": "https://example.com/hooks/valyu",
        "email_alerts": false,
        "email_recipients": null,
        "digest": {
            "every": "week",
            "at": "08:00",
            "timezone": "Europe/London",
            "days": [1, 4],
            "next_run_at": "2026-11-02T08:00:00+00:00"
        },
        "deep_research": {
            "mode": "fast",
            "query": null,
            "settings": { "output_formats": ["markdown"] }
        },
        "webhook_secret": "9f2c4e1ab37d58c06e9a1f4b2d7c3e8a5b0f6d1c9e4a7b2f8d3c6e1a0b5f9d47",
        "created_at": "2026-10-28T10:00:00Z",
        "updated_at": "2026-10-28T10:00:00Z"
    })
}

fn alert_json() -> serde_json::Value {
    json!({
        "id": ALERT_ID,
        "monitor_id": MONITOR_ID,
        "monitor_name": "CRISPR delivery",
        "query": "in vivo CRISPR base editing",
        "story_id": null,
        "item": {
            "title": "Lipid nanoparticle delivery of adenine base editors in non-human primates",
            "url": "https://arxiv.org/abs/2610.31703",
            "authors": ["Ana Ruiz", "Wei Chen"],
            "published_at": "2026-10-27",
            "doi": "10.48550/arXiv.2610.31703",
            "source": "arxiv",
            "categories": ["q-bio.GN"],
            "journal": null
        },
        "score": 0.9712,
        "status": "started",
        "status_reason": null,
        "deepresearch_id": "94771a01-b6eb-4468-a7fb-0547c4ed0c10",
        "matched_at": "2026-10-28T11:37:00.412+00:00",
        "started_at": "2026-10-28T11:37:36.208+00:00"
    })
}

/// Protects the wire contract of every Monitor route: a wrong method, path segment,
/// query parameter or PATCH body would send customers' requests to the wrong place.
#[tokio::test]
async fn test_monitor_routes_methods_paths_and_bodies() {
    let feedback = json!({ "alert_id": ALERT_ID, "item_title": "Paper", "is_match": false, "feedback": "Off topic.", "created_at": "2026-10-28T12:00:00Z" });
    let (base_url, recorded) = start_mock_server(vec![
        MockResponse::json(201, monitor_json()),
        MockResponse::json(
            200,
            json!({ "monitors": [monitor_json()], "has_more": false }),
        ),
        MockResponse::json(200, monitor_json()),
        MockResponse::json(200, monitor_json()),
        MockResponse::json(200, monitor_json()),
        MockResponse::json(200, monitor_json()),
        MockResponse::json(
            200,
            json!({ "delivered": false, "status_code": 500, "error": "http 500" }),
        ),
        MockResponse::json(200, monitor_json()),
        MockResponse::json(200, json!({ "alerts": [alert_json()], "has_more": true })),
        MockResponse::json(200, alert_json()),
        MockResponse::json(200, feedback.clone()),
        MockResponse::json(200, json!({ "feedback": null })),
        MockResponse::json(200, json!({ "alert_id": ALERT_ID, "deleted": true })),
        MockResponse::json(200, json!({ "feedback": [feedback], "has_more": false })),
        MockResponse::json(200, json!({ "id": MONITOR_ID, "deleted": true })),
    ])
    .await;
    let client = ValyuClient::with_base_url("val_test", &base_url);

    let created = client
        .monitor_create(
            &MonitorCreateRequest::new("in vivo CRISPR base editing")
                .with_name("CRISPR delivery")
                .with_sources(["arxiv", "pubmed", "patents_us"])
                .with_webhook_url("https://example.com/hooks/valyu")
                .with_digest(MonitorDigest::weekly([1, 4]))
                .with_deep_research(MonitorDeepResearchOptions::new().with_mode(MonitorMode::Fast)),
        )
        .await
        .unwrap();
    let digest = created.digest.as_ref().unwrap();
    assert_eq!(digest.every, Some(MonitorDigestEvery::Week));
    assert_eq!(digest.days, Some(Some(vec![1, 4])));
    assert_eq!(
        created.deep_research.as_ref().unwrap().mode,
        MonitorMode::Fast
    );

    let list = client
        .monitor_list(Some(&MonitorListOptions {
            limit: Some(20),
            offset: Some(0),
        }))
        .await
        .unwrap();
    assert_eq!(list.monitors.len(), 1);
    client.monitor_get(MONITOR_ID).await.unwrap();
    client
        .monitor_update(
            MONITOR_ID,
            &MonitorUpdateRequest::new()
                .clear_name()
                .clear_email_recipients()
                .with_deep_research(MonitorDeepResearchOptions::new().clear_query()),
        )
        .await
        .unwrap();
    client.monitor_pause(MONITOR_ID).await.unwrap();
    client.monitor_resume(MONITOR_ID).await.unwrap();
    let test_wh = client.monitor_test_webhook(MONITOR_ID).await.unwrap();
    assert!(!test_wh.delivered);
    assert_eq!(test_wh.receiver_status_code, Some(500));
    assert_eq!(test_wh.receiver_error.as_deref(), Some("http 500"));
    client
        .monitor_rotate_webhook_secret(MONITOR_ID)
        .await
        .unwrap();
    let alerts = client
        .monitor_alerts_list(Some(&MonitorAlertsListOptions {
            monitor_id: Some(MONITOR_ID.into()),
            status: Some(MonitorAlertStatus::Started),
            since: Some("2026-11-10T00:00:00+00:00".into()),
            limit: Some(10),
            ..Default::default()
        }))
        .await
        .unwrap();
    assert!(alerts.has_more);
    assert_eq!(alerts.alerts[0].status, MonitorAlertStatus::Started);
    let alert = client.monitor_alerts_get(ALERT_ID).await.unwrap();
    assert_eq!(alert.score, Some(0.9712));
    let fb = client
        .monitor_feedback_submit(
            ALERT_ID,
            &MonitorFeedbackRequest::new(false).with_feedback("Off topic."),
        )
        .await
        .unwrap();
    assert!(!fb.is_match);
    assert!(client
        .monitor_feedback_get(ALERT_ID)
        .await
        .unwrap()
        .is_none());
    assert!(
        client
            .monitor_feedback_delete(ALERT_ID)
            .await
            .unwrap()
            .deleted
    );
    assert_eq!(
        client
            .monitor_feedback_list(MONITOR_ID, Some(50))
            .await
            .unwrap()
            .feedback
            .len(),
        1
    );
    assert!(client.monitor_delete(MONITOR_ID).await.unwrap().deleted);

    let reqs = recorded.lock().unwrap();
    let routes: Vec<(&str, &str)> = reqs
        .iter()
        .map(|r| (r.method.as_str(), r.target.as_str()))
        .collect();
    let m = format!("/v1/monitor/{MONITOR_ID}");
    let a = format!("/v1/monitor/alerts/{ALERT_ID}");
    let fb_path = format!("{a}/feedback");
    let expected: Vec<(&str, String)> = vec![
        ("POST", "/v1/monitor".into()),
        ("GET", "/v1/monitor?limit=20&offset=0".into()),
        ("GET", m.clone()),
        ("PATCH", m.clone()),
        ("PATCH", m.clone()),
        ("PATCH", m.clone()),
        ("POST", format!("{m}/webhook/test")),
        ("POST", format!("{m}/webhook/rotate")),
        (
            "GET",
            format!("/v1/monitor/alerts?monitor_id={MONITOR_ID}&status=started&since=2026-11-10T00%3A00%3A00%2B00%3A00&limit=10"),
        ),
        ("GET", a.clone()),
        ("POST", fb_path.clone()),
        ("GET", fb_path.clone()),
        ("DELETE", fb_path),
        ("GET", format!("{m}/feedback?limit=50")),
        ("DELETE", m),
    ];
    let expected: Vec<(&str, &str)> = expected
        .iter()
        .map(|(meth, path)| (*meth, path.as_str()))
        .collect();
    assert_eq!(routes, expected);

    let body = |i: usize| -> serde_json::Value { serde_json::from_str(&reqs[i].body).unwrap() };
    assert_eq!(
        body(0),
        json!({
            "query": "in vivo CRISPR base editing",
            "name": "CRISPR delivery",
            "sources": ["arxiv", "pubmed", "patents_us"],
            "webhook_url": "https://example.com/hooks/valyu",
            "digest": { "every": "week", "days": [1, 4] },
            "deep_research": { "mode": "fast" }
        })
    );
    assert_eq!(
        body(3),
        json!({ "name": null, "email_recipients": null, "deep_research": { "query": null } })
    );
    assert_eq!(body(4), json!({ "active": false }));
    assert_eq!(body(5), json!({ "active": true }));
    assert_eq!(body(6), json!({}));
    assert_eq!(
        body(10),
        json!({ "is_match": false, "feedback": "Off topic." })
    );
    assert!(reqs[2].body.is_empty());
    assert!(reqs.iter().all(|r| r
        .headers
        .iter()
        .any(|(k, v)| k == "x-api-key" && v == "val_test")));
}

/// Protects structured RFC 9457 error mapping so callers can branch on `code`
/// and recover the existing monitor id from a `409 monitor_exists`.
#[tokio::test]
async fn test_monitor_problem_error() {
    let (base_url, _recorded) = start_mock_server(vec![MockResponse::json(
        409,
        json!({
            "code": "monitor_exists",
            "detail": "You already have a monitor with this query.",
            "hint": "Update the existing monitor instead.",
            "retryable": false,
            "instance": "tx_999",
            "recovery": { "monitor_id": MONITOR_ID }
        }),
    )])
    .await;
    let client = ValyuClient::with_base_url("val_test", &base_url);
    match client
        .monitor_create(&MonitorCreateRequest::new("dup"))
        .await
        .unwrap_err()
    {
        ValyuError::Problem(p) => {
            assert_eq!(p.status, 409);
            assert_eq!(p.code.as_deref(), Some("monitor_exists"));
            assert_eq!(p.request_id.as_deref(), Some("tx_999"));
            assert_eq!(p.recovery.unwrap()["monitor_id"], MONITOR_ID);
        }
        other => panic!("expected Problem, got {other:?}"),
    }
}

/// A problem's message must carry the API's actionable hint when there is one
/// (e.g. "raise the key's spend cap"), and stay unchanged when there is none.
#[test]
fn test_problem_display_appends_hint_only_when_present() {
    let mut problem = ProblemDetail {
        status: 402,
        code: Some("spend_cap_reached".into()),
        detail: "This API key has reached its spend cap.".into(),
        hint: Some("Raise the key's spend cap, then resume the monitor.".into()),
        retryable: Some(false),
        request_id: None,
        field_errors: None,
        recovery: None,
        rate_limit: None,
    };
    assert_eq!(
        ValyuError::Problem(Box::new(problem.clone())).to_string(),
        "API error (402): This API key has reached its spend cap. Raise the key's spend cap, then resume the monitor."
    );
    problem.detail = "This API key has reached its spend cap".into();
    assert_eq!(
        ValyuError::Problem(Box::new(problem.clone())).to_string(),
        "API error (402): This API key has reached its spend cap. Raise the key's spend cap, then resume the monitor."
    );
    problem.hint = None;
    assert_eq!(
        ValyuError::Problem(Box::new(problem)).to_string(),
        "API error (402): This API key has reached its spend cap"
    );
}

/// Protects alerts whose `score` is null or absent and the `story_id` field; a
/// required `f64` here made whole alert pages fail to deserialize.
#[test]
fn test_monitor_alert_score_null_and_story_id() {
    let mut value = alert_json();
    value["score"] = serde_json::Value::Null;
    value["story_id"] = json!("story-2026-10-28-01");
    let alert: MonitorAlert = serde_json::from_value(value.clone()).unwrap();
    assert_eq!(alert.score, None);
    assert_eq!(alert.story_id.as_deref(), Some("story-2026-10-28-01"));

    let obj = value.as_object_mut().unwrap();
    obj.remove("score");
    obj.remove("story_id");
    let alert: MonitorAlert = serde_json::from_value(value).unwrap();
    assert_eq!(alert.score, None);
    assert_eq!(alert.story_id, None);
}

/// Protects fields the API adds after this SDK version: they must be readable from
/// `extra` (on the alert and its item) and survive a round trip, not be dropped.
#[test]
fn test_monitor_alert_keeps_unknown_fields() {
    let mut value = alert_json();
    value["new_top_level"] = json!({"a": 1});
    value["item"]["nct_id"] = json!("NCT05556512");
    let alert: MonitorAlert = serde_json::from_value(value).unwrap();
    assert_eq!(alert.extra["new_top_level"]["a"], 1);
    assert_eq!(alert.item.extra["nct_id"], "NCT05556512");
    let back = serde_json::to_value(&alert).unwrap();
    assert_eq!(back["item"]["nct_id"], "NCT05556512");
}

/// Protects forward compatibility: a status, cadence or mode added server-side
/// must not break deserialization, and every value must round-trip unchanged.
#[test]
fn test_monitor_enums_round_trip_known_and_unknown_values() {
    for (raw, expected) in [
        ("alert_only", MonitorAlertStatus::AlertOnly),
        ("scheduled", MonitorAlertStatus::Scheduled),
        ("starting", MonitorAlertStatus::Starting),
        ("started", MonitorAlertStatus::Started),
        ("failed", MonitorAlertStatus::Failed),
        ("skipped", MonitorAlertStatus::Skipped),
        ("superseded", MonitorAlertStatus::Other("superseded".into())),
    ] {
        let parsed: MonitorAlertStatus = serde_json::from_value(json!(raw)).unwrap();
        assert_eq!(parsed, expected);
        assert_eq!(serde_json::to_value(&parsed).unwrap(), json!(raw));
    }

    let mut monitor = monitor_json();
    monitor["digest"]["every"] = json!("fortnight");
    monitor["deep_research"]["mode"] = json!("ultra");
    let parsed: valyu::Monitor = serde_json::from_value(monitor.clone()).unwrap();
    assert_eq!(
        parsed.digest.as_ref().unwrap().every,
        Some(MonitorDigestEvery::Other("fortnight".into()))
    );
    assert_eq!(
        parsed.deep_research.as_ref().unwrap().mode,
        MonitorMode::Other("ultra".into())
    );
    assert_eq!(
        serde_json::to_value(&parsed.digest).unwrap(),
        monitor["digest"]
    );
    assert_eq!(
        serde_json::to_value(&parsed.deep_research).unwrap(),
        monitor["deep_research"]
    );
}

/// Protects the `digest` / `deep_research` shape: each is `null` when off and an
/// object when on. Regressions this catches: a required (non-`Option`) field making
/// every alert-only monitor fail to parse, and `clear_deep_research()` being dropped
/// from a PATCH (research silently stays on) or untouched features being sent.
#[test]
fn test_monitor_digest_and_research_null_or_object() {
    let mut off = monitor_json();
    off["digest"] = serde_json::Value::Null;
    off["deep_research"] = serde_json::Value::Null;
    let parsed: valyu::Monitor = serde_json::from_value(off).unwrap();
    assert!(parsed.digest.is_none());
    assert!(parsed.deep_research.is_none());

    let parsed: valyu::Monitor = serde_json::from_value(monitor_json()).unwrap();
    let digest = parsed.digest.unwrap();
    assert_eq!(digest.at.as_deref(), Some("08:00"));
    assert_eq!(digest.timezone.as_deref(), Some("Europe/London"));
    assert_eq!(
        digest.next_run_at.as_deref(),
        Some("2026-11-02T08:00:00+00:00")
    );
    let research = parsed.deep_research.unwrap();
    assert_eq!(research.query, None);
    assert_eq!(research.settings["output_formats"][0], "markdown");

    let update = MonitorUpdateRequest::new().clear_deep_research();
    assert_eq!(
        serde_json::to_value(&update).unwrap(),
        json!({ "deep_research": null })
    );
    // A response digest passed back in must not send the response-only `next_run_at`.
    let update = MonitorUpdateRequest::new()
        .clear_digest()
        .with_digest(digest)
        .with_deep_research(MonitorDeepResearchOptions::new());
    assert_eq!(
        serde_json::to_value(&update).unwrap(),
        json!({
            "digest": { "every": "week", "at": "08:00", "timezone": "Europe/London", "days": [1, 4] },
            "deep_research": {}
        })
    );
}

const DOCS_SECRET: &str = "9f2c4e1ab37d58c06e9a1f4b2d7c3e8a5b0f6d1c9e4a7b2f8d3c6e1a0b5f9d47";
const DOCS_TIMESTAMP: &str = "1793187461";
const DOCS_WEBHOOK_ID: &str = "c41d9e02-7f6a-4b8e-a1d3-5e2f9c0b7a64:started";
const DOCS_V1_SIGNATURE: &str = "v1,PQn6tlAtsYpTR6f3QuL1LyY0joYFm9FIAl7LHEnwaHo=";
const DOCS_LEGACY_SIGNATURE: &str =
    "sha256=e88fbaa28f8411cb5db285344b7b56ee59cd178262402a1c1ac87823f4b5dff6";
const DOCS_BODY: &str = r#"{"type":"monitor.alert","monitor_id":"8f3c2a10-5b1e-4c3a-9d2e-7a1b6c0d4e11","alert":{"id":"c41d9e02-7f6a-4b8e-a1d3-5e2f9c0b7a64","monitor_id":"8f3c2a10-5b1e-4c3a-9d2e-7a1b6c0d4e11","query":"in vivo CRISPR base editing","item":{"title":"Lipid nanoparticle delivery of adenine base editors in non-human primates","url":"https://arxiv.org/abs/2610.31703"},"score":0.9712,"status":"started","status_reason":null,"deepresearch_id":"94771a01-b6eb-4468-a7fb-0547c4ed0c10","matched_at":"2026-10-28T11:37:00.412+00:00","started_at":"2026-10-28T11:37:36.208+00:00"}}"#;
const DOCS_NOW: i64 = 1_793_187_461;

/// Protects interoperability with the published Monitor webhook test vector: both
/// signatures were produced by the API, not by this SDK, so a wrong key derivation
/// (hex vs base64 secret), message layout or encoding fails here.
#[test]
fn test_monitor_webhook_published_test_vector() {
    let std_opts = MonitorWebhookVerifyOptions::new()
        .with_webhook_id(DOCS_WEBHOOK_ID)
        .with_now_seconds(DOCS_NOW);
    let legacy_opts = MonitorWebhookVerifyOptions::new().with_now_seconds(DOCS_NOW);

    assert!(verify_monitor_webhook_signature(
        DOCS_BODY,
        DOCS_V1_SIGNATURE,
        DOCS_TIMESTAMP,
        DOCS_SECRET,
        &std_opts
    ));
    assert!(verify_monitor_webhook_signature(
        DOCS_BODY.as_bytes(),
        DOCS_V1_SIGNATURE,
        DOCS_TIMESTAMP,
        format!("whsec_{DOCS_SECRET}"),
        &std_opts,
    ));
    assert!(verify_monitor_webhook_signature(
        DOCS_BODY,
        format!("v1,bm90LXRoZS1zaWduYXR1cmU= {DOCS_V1_SIGNATURE}"),
        DOCS_TIMESTAMP,
        DOCS_SECRET,
        &std_opts,
    ));
    assert!(verify_monitor_webhook_signature(
        DOCS_BODY,
        DOCS_LEGACY_SIGNATURE,
        DOCS_TIMESTAMP,
        DOCS_SECRET,
        &legacy_opts
    ));
    assert!(verify_contents_webhook_signature(
        DOCS_BODY,
        DOCS_LEGACY_SIGNATURE,
        DOCS_TIMESTAMP,
        DOCS_SECRET
    ));

    // One changed byte anywhere must fail.
    let tampered = DOCS_BODY.replace("0.9712", "0.9713");
    assert!(!verify_monitor_webhook_signature(
        &tampered,
        DOCS_V1_SIGNATURE,
        DOCS_TIMESTAMP,
        DOCS_SECRET,
        &std_opts
    ));
    assert!(!verify_monitor_webhook_signature(
        &tampered,
        DOCS_LEGACY_SIGNATURE,
        DOCS_TIMESTAMP,
        DOCS_SECRET,
        &legacy_opts
    ));
    assert!(!verify_monitor_webhook_signature(
        DOCS_BODY,
        DOCS_V1_SIGNATURE,
        DOCS_TIMESTAMP,
        DOCS_SECRET,
        &MonitorWebhookVerifyOptions::new()
            .with_webhook_id("c41d9e02-7f6a-4b8e-a1d3-5e2f9c0b7a64:failed")
            .with_now_seconds(DOCS_NOW),
    ));
    assert!(!verify_monitor_webhook_signature(
        DOCS_BODY,
        DOCS_V1_SIGNATURE,
        "1793187462",
        DOCS_SECRET,
        &std_opts
    ));
    // Each scheme only accepts its own signature format.
    assert!(!verify_monitor_webhook_signature(
        DOCS_BODY,
        DOCS_LEGACY_SIGNATURE,
        DOCS_TIMESTAMP,
        DOCS_SECRET,
        &std_opts
    ));
    assert!(!verify_monitor_webhook_signature(
        DOCS_BODY,
        DOCS_V1_SIGNATURE,
        DOCS_TIMESTAMP,
        DOCS_SECRET,
        &legacy_opts
    ));

    // Replay window: 300 s by default, disabled with `None`.
    let late = MonitorWebhookVerifyOptions::new()
        .with_webhook_id(DOCS_WEBHOOK_ID)
        .with_now_seconds(DOCS_NOW + 301);
    assert!(!verify_monitor_webhook_signature(
        DOCS_BODY,
        DOCS_V1_SIGNATURE,
        DOCS_TIMESTAMP,
        DOCS_SECRET,
        &late
    ));
    assert!(verify_monitor_webhook_signature(
        DOCS_BODY,
        DOCS_V1_SIGNATURE,
        DOCS_TIMESTAMP,
        DOCS_SECRET,
        &late.with_tolerance_seconds(None),
    ));

    match serde_json::from_str::<MonitorWebhookEvent>(DOCS_BODY).unwrap() {
        MonitorWebhookEvent::Alert { monitor_id, alert } => {
            assert_eq!(monitor_id, MONITOR_ID);
            assert_eq!(alert.status, MonitorAlertStatus::Started);
            assert_eq!(alert.score, Some(0.9712));
            assert_eq!(alert.story_id, None);
        }
        other => panic!("expected monitor.alert, got {other:?}"),
    }
    let unknown: MonitorWebhookEvent =
        serde_json::from_str(r#"{"type":"monitor.future","x":1}"#).unwrap();
    assert!(matches!(unknown, MonitorWebhookEvent::Unknown));
}

/// Protects receivers from crashes on hostile input: every malformed header or
/// body must be rejected with `false`, never a panic.
#[test]
fn test_webhook_verification_rejects_malformed_input() {
    let std_opts = MonitorWebhookVerifyOptions::new()
        .with_webhook_id(DOCS_WEBHOOK_ID)
        .with_now_seconds(DOCS_NOW);
    let no_window = MonitorWebhookVerifyOptions::new().with_tolerance_seconds(None);
    let non_utf8: &[u8] = &[0xff, 0xfe, 0xfd];

    for options in [&std_opts, &no_window] {
        for (payload, signature, timestamp, secret) in [
            (
                DOCS_BODY.as_bytes(),
                "".as_bytes(),
                DOCS_TIMESTAMP.as_bytes(),
                DOCS_SECRET.as_bytes(),
            ),
            (
                DOCS_BODY.as_bytes(),
                DOCS_V1_SIGNATURE.as_bytes(),
                b"".as_slice(),
                DOCS_SECRET.as_bytes(),
            ),
            (
                DOCS_BODY.as_bytes(),
                DOCS_V1_SIGNATURE.as_bytes(),
                DOCS_TIMESTAMP.as_bytes(),
                b"".as_slice(),
            ),
            (
                b"".as_slice(),
                b"".as_slice(),
                b"".as_slice(),
                b"".as_slice(),
            ),
            (
                DOCS_BODY.as_bytes(),
                b"   \t ".as_slice(),
                DOCS_TIMESTAMP.as_bytes(),
                DOCS_SECRET.as_bytes(),
            ),
            (
                DOCS_BODY.as_bytes(),
                DOCS_V1_SIGNATURE.as_bytes(),
                "１７９３１８７４６１".as_bytes(),
                DOCS_SECRET.as_bytes(),
            ),
            (
                DOCS_BODY.as_bytes(),
                DOCS_V1_SIGNATURE.as_bytes(),
                b"-1793187461".as_slice(),
                DOCS_SECRET.as_bytes(),
            ),
            (
                DOCS_BODY.as_bytes(),
                DOCS_V1_SIGNATURE.as_bytes(),
                b"+1793187461".as_slice(),
                DOCS_SECRET.as_bytes(),
            ),
            (
                DOCS_BODY.as_bytes(),
                DOCS_V1_SIGNATURE.as_bytes(),
                b"99999999999999999999999".as_slice(),
                DOCS_SECRET.as_bytes(),
            ),
            (
                DOCS_BODY.as_bytes(),
                DOCS_V1_SIGNATURE.as_bytes(),
                non_utf8,
                DOCS_SECRET.as_bytes(),
            ),
            (
                non_utf8,
                DOCS_V1_SIGNATURE.as_bytes(),
                DOCS_TIMESTAMP.as_bytes(),
                DOCS_SECRET.as_bytes(),
            ),
            (
                DOCS_BODY.as_bytes(),
                non_utf8,
                DOCS_TIMESTAMP.as_bytes(),
                DOCS_SECRET.as_bytes(),
            ),
            (
                DOCS_BODY.as_bytes(),
                DOCS_V1_SIGNATURE.as_bytes(),
                DOCS_TIMESTAMP.as_bytes(),
                non_utf8,
            ),
            (
                DOCS_BODY.as_bytes(),
                "v1,PQn6tlAtsYpTR6f3QuL1LyY0joYFm9FIAl7LHEnwaHé".as_bytes(),
                DOCS_TIMESTAMP.as_bytes(),
                DOCS_SECRET.as_bytes(),
            ),
            (
                DOCS_BODY.as_bytes(),
                DOCS_V1_SIGNATURE.as_bytes(),
                DOCS_TIMESTAMP.as_bytes(),
                "sécret-ñ".as_bytes(),
            ),
            (
                DOCS_BODY.as_bytes(),
                DOCS_V1_SIGNATURE.as_bytes(),
                DOCS_TIMESTAMP.as_bytes(),
                b"whsec_".as_slice(),
            ),
            (
                DOCS_BODY.as_bytes(),
                DOCS_V1_SIGNATURE.as_bytes(),
                DOCS_TIMESTAMP.as_bytes(),
                b"not base64!".as_slice(),
            ),
        ] {
            assert!(!verify_monitor_webhook_signature(
                payload, signature, timestamp, secret, options
            ));
            assert!(!verify_contents_webhook_signature(
                payload, signature, timestamp, secret
            ));
        }
    }

    let empty_id = MonitorWebhookVerifyOptions::new()
        .with_webhook_id("")
        .with_now_seconds(DOCS_NOW);
    assert!(!verify_monitor_webhook_signature(
        DOCS_BODY,
        DOCS_V1_SIGNATURE,
        DOCS_TIMESTAMP,
        DOCS_SECRET,
        &empty_id
    ));
    let far_future = MonitorWebhookVerifyOptions::new().with_now_seconds(i64::MIN);
    assert!(!verify_monitor_webhook_signature(
        DOCS_BODY,
        DOCS_LEGACY_SIGNATURE,
        DOCS_TIMESTAMP,
        DOCS_SECRET,
        &far_future
    ));

    // One-line header-map verifier (auto-detects Standard Webhooks or legacy X-Valyu-*)
    let clock = MonitorWebhookVerifyOptions::new().with_now_seconds(DOCS_NOW);
    assert!(verify_monitor_webhook_with_options(
        DOCS_BODY,
        [
            ("Webhook-Id", DOCS_WEBHOOK_ID),
            ("Webhook-Timestamp", DOCS_TIMESTAMP),
            ("Webhook-Signature", DOCS_V1_SIGNATURE),
        ],
        DOCS_SECRET,
        &clock,
    ));
    assert!(verify_monitor_webhook_with_options(
        DOCS_BODY,
        [
            ("X-Valyu-Timestamp", DOCS_TIMESTAMP),
            ("X-Valyu-Signature", DOCS_LEGACY_SIGNATURE),
        ],
        DOCS_SECRET,
        &clock,
    ));
    // A failing Standard signature falls back to the Valyu one; raw byte bodies work.
    assert!(verify_monitor_webhook_with_options(
        DOCS_BODY.as_bytes(),
        [
            ("webhook-id", DOCS_WEBHOOK_ID),
            ("webhook-timestamp", DOCS_TIMESTAMP),
            ("webhook-signature", "v1,AAAA"),
            ("x-valyu-timestamp", DOCS_TIMESTAMP),
            ("x-valyu-signature", DOCS_LEGACY_SIGNATURE),
        ],
        DOCS_SECRET,
        &clock,
    ));
    // A repeated timestamp header is rejected rather than picking one.
    assert!(!verify_monitor_webhook_with_options(
        DOCS_BODY,
        [
            ("X-Valyu-Timestamp", DOCS_TIMESTAMP),
            ("X-Valyu-Timestamp", "1"),
            ("X-Valyu-Signature", DOCS_LEGACY_SIGNATURE),
        ],
        DOCS_SECRET,
        &clock,
    ));

    // MonitorExtract serializes cleanly on create request
    let extract_req = MonitorCreateRequest::new("extract test").with_extract(MonitorExtract::new(
        json!({ "type": "object", "properties": { "method": { "type": "string" } } }),
    ));
    let extract_json = serde_json::to_value(&extract_req).unwrap();
    assert_eq!(extract_json["extract"]["schema"]["type"], "object");

    // Update can set JSON output or turn it off with an explicit null.
    let set =
        MonitorUpdateRequest::new().with_extract(MonitorExtract::new(json!({ "type": "object" })));
    assert_eq!(
        serde_json::to_value(&set).unwrap()["extract"]["schema"]["type"],
        "object"
    );
    let cleared = serde_json::to_value(MonitorUpdateRequest::new().clear_extract()).unwrap();
    assert!(cleared.as_object().unwrap().contains_key("extract") && cleared["extract"].is_null());
}

/// Protects the upgrade path from crates.io 0.3.1: `DeliverableType`,
/// `DeliverableStatus` and the `serde_json::Value` deliverables builder must keep
/// compiling and produce the same request body.
#[test]
fn test_deliverables_compatible_with_0_3_1() {
    let request = DeepResearchCreateRequest::new("Market research").with_deliverables(vec![
        json!("Excel file with company data"),
        json!(Deliverable {
            deliverable_type: DeliverableType::Pptx,
            description: "10-slide presentation summarizing findings".to_string(),
            columns: None,
            include_headers: None,
            sheet_name: None,
            slides: Some(10),
            template: None,
        }),
    ]);
    let body = serde_json::to_value(&request).unwrap();
    assert_eq!(
        body["deliverables"],
        json!([
            "Excel file with company data",
            { "type": "pptx", "description": "10-slide presentation summarizing findings", "slides": 10 }
        ])
    );

    let typed = DeepResearchCreateRequest::new("Market research").with_deliverables([
        valyu::DeliverableInput::from(DeliverableType::Csv),
        Deliverable::new(DeliverableType::Xlsx, "Trials table")
            .with_columns(["NCT ID", "Phase"])
            .with_sheet_name("Trials")
            .into(),
    ]);
    assert_eq!(
        serde_json::to_value(&typed).unwrap()["deliverables"],
        json!([
            "csv",
            { "type": "xlsx", "description": "Trials table", "columns": ["NCT ID", "Phase"], "sheetName": "Trials" }
        ])
    );

    let status: DeepResearchStatusResponse = serde_json::from_value(json!({
        "success": true,
        "status": "completed",
        "deliverables": [
            { "id": "d1", "request": "csv", "type": "csv", "status": "completed", "title": "data.csv", "url": "https://example.com/d1", "s3_key": "k1", "row_count": 12, "column_count": 3, "created_at": 1793187461 },
            { "id": "d2", "request": "pptx", "type": "pptx", "status": "failed", "title": "deck.pptx", "url": "", "s3_key": "", "error": "render failed" }
        ],
        "pending_deliverables": [
            { "id": "d3", "request": "docx", "type": "docx", "status": "queued_for_review", "title": "memo.docx", "url": "", "s3_key": "" }
        ]
    }))
    .unwrap();
    let done = status.deliverables.unwrap();
    assert_eq!(done[0].status, DeliverableStatus::Completed);
    assert_eq!(done[1].status, DeliverableStatus::Failed);
    let pending = status.pending_deliverables.unwrap();
    assert_eq!(
        pending[0].status,
        DeliverableStatus::Other("queued_for_review".into())
    );
    assert_eq!(
        serde_json::to_value(&pending[0].status).unwrap(),
        json!("queued_for_review")
    );
    assert_eq!(
        serde_json::from_value::<DeliverableType>(json!("md")).unwrap(),
        DeliverableType::Other("md".into())
    );
}

/// Protects the digest of a monitor with research off, which carries
/// `"deepresearch_id": null`; a required `String` made the whole event fail to parse.
#[test]
fn test_monitor_digest_without_research_parses() {
    let body = json!({
        "type": "monitor.digest",
        "monitor_id": "m1",
        "deepresearch_id": null,
        "alerts": [alert_json()]
    });
    match serde_json::from_value::<MonitorWebhookEvent>(body).unwrap() {
        MonitorWebhookEvent::Digest {
            deepresearch_id,
            alerts,
            ..
        } => {
            assert_eq!(deepresearch_id, None);
            assert_eq!(alerts.len(), 1);
        }
        other => panic!("expected a digest, got {other:?}"),
    }
}

/// Protects clinical trial and patent alerts: their structured facts must parse,
/// including null values and a `changes` list of mixed value types, or whole
/// alert pages would fail to deserialize.
#[test]
fn test_monitor_alert_clinical_trial_and_patent_facts_parse() {
    let mut trial = alert_json();
    trial["clinical_trial"] = json!({
        "nct_id": "NCT05556512", "is_new": false, "overall_status": "COMPLETED",
        "phases": ["PHASE3"], "study_type": "INTERVENTIONAL", "enrollment": null,
        "sponsor": "Eli Lilly and Company", "first_post_date": "2022-09-27",
        "primary_completion_date": null, "completion_date": null,
        "results_first_post_date": null, "has_results": false,
        "changes": [{"field": "overall_status", "from": "ACTIVE_NOT_RECRUITING", "to": "COMPLETED"},
                    {"field": "enrollment", "from": 400, "to": 512}]
    });
    let alert: MonitorAlert = serde_json::from_value(trial).unwrap();
    let ct = alert.clinical_trial.unwrap();
    assert_eq!(ct.nct_id.as_deref(), Some("NCT05556512"));
    assert_eq!(ct.enrollment, None);
    let changes = ct.changes.unwrap();
    assert_eq!(changes[0].to, "COMPLETED");
    assert_eq!(changes[1].from, 400);

    let mut patent = alert_json();
    patent["patent"] = json!({"patent_uid": "US:12345678", "patent_number": "12345678",
        "kind_code": "B2", "assignee": null, "filing_date": "2024-01-15", "ipc": "A61K"});
    let alert: MonitorAlert = serde_json::from_value(patent).unwrap();
    assert_eq!(alert.patent.unwrap().kind_code.as_deref(), Some("B2"));
    assert!(alert.clinical_trial.is_none());
}

/// Protects reading a monitor the system paused: `paused_reason` must parse to the
/// known variant, and a reason the API adds later must parse to `Other` instead of
/// failing the whole monitor (and every list page it is on).
#[test]
fn test_monitor_paused_reason_parses_known_and_future_values() {
    let mut body = monitor_json();
    body["active"] = json!(false);
    body["paused_reason"] = json!("spend_cap_reached");
    let monitor: valyu::Monitor = serde_json::from_value(body.clone()).unwrap();
    assert_eq!(
        monitor.paused_reason,
        Some(MonitorPausedReason::SpendCapReached)
    );

    body["paused_reason"] = json!("subscription_required");
    let monitor: valyu::Monitor = serde_json::from_value(body.clone()).unwrap();
    assert_eq!(
        monitor.paused_reason,
        Some(MonitorPausedReason::SubscriptionRequired)
    );

    body["paused_reason"] = json!("plan_downgraded");
    let monitor: valyu::Monitor = serde_json::from_value(body).unwrap();
    assert_eq!(
        monitor.paused_reason,
        Some(MonitorPausedReason::Other("plan_downgraded".into()))
    );

    let active: valyu::Monitor = serde_json::from_value(monitor_json()).unwrap();
    assert_eq!(active.paused_reason, None);
}

/// Protects receivers of `monitor.paused`: it must parse to the typed `Paused`
/// event with its reason, not fall through to `Unknown` and be dropped.
#[test]
fn test_monitor_paused_webhook_event_parses() {
    let body = json!({
        "type": "monitor.paused",
        "monitor_id": MONITOR_ID,
        "paused_reason": "insufficient_credits",
        "paused_at": "2026-12-10T00:05:00Z"
    });
    match serde_json::from_value::<MonitorWebhookEvent>(body).unwrap() {
        MonitorWebhookEvent::Paused {
            monitor_id,
            paused_reason,
            paused_at,
        } => {
            assert_eq!(monitor_id, MONITOR_ID);
            assert_eq!(paused_reason, MonitorPausedReason::InsufficientCredits);
            assert_eq!(paused_at, "2026-12-10T00:05:00Z");
        }
        other => panic!("expected monitor.paused, got {other:?}"),
    }
}

/// Protects DeepResearch status parsing when a deliverable omits optional or internal
/// fields (`s3_key`, `request`, `url`, `title`): one missing field must not make the
/// whole status response fail to deserialize.
#[test]
fn test_deliverable_result_tolerates_missing_fields() {
    let value = json!({"id": "d1", "type": "csv", "status": "pending"});
    let d: valyu::DeliverableResult = serde_json::from_value(value).unwrap();
    assert_eq!(d.id, "d1");
    assert!(d.s3_key.is_empty() && d.url.is_empty());
}
