use reqwest::{Client, StatusCode};
use serde_json::Value;
use std::env;

/// Independent Agecon REST API Test Client.
/// Connects strictly through public HTTP endpoints (no internal database access).
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = env::args().collect();
    let base_url = args
        .windows(2)
        .find(|w| w[0] == "--base-url")
        .map(|w| w[1].trim_end_matches('/').to_string())
        .unwrap_or_else(|| "http://127.0.0.1:8000".to_string());

    let unapproved_id = args
        .windows(2)
        .find(|w| w[0] == "--unapproved-id")
        .map(|w| w[1].clone());

    let client = Client::new();
    println!("Agecon Independent REST Test Client -> {base_url}\n");

    // 1. Test missing business returns 404
    let missing_url = format!("{base_url}/api/agent/businesses/00000000-0000-0000-0000-000000000000");
    let missing_resp = client.get(&missing_url).send().await?;
    assert_eq!(
        missing_resp.status(),
        StatusCode::NOT_FOUND,
        "Expected 404 for missing business"
    );
    println!("[PASS] Missing business ID rejected with 404 Not Found");

    // 2. Test unapproved business (if provided) returns 403
    if let Some(uid) = unapproved_id {
        let unapproved_url = format!("{base_url}/api/agent/businesses/{uid}");
        let resp = client.get(&unapproved_url).send().await?;
        assert_eq!(
            resp.status(),
            StatusCode::FORBIDDEN,
            "Expected 403 for unapproved business {uid}"
        );
        println!("[PASS] Unapproved business {uid} rejected with 403 Forbidden");
    }

    // 3. Test llms.txt discovery index
    let llms_resp = client.get(format!("{base_url}/llms.txt")).send().await?;
    assert_eq!(llms_resp.status(), StatusCode::OK);
    let llms_text = llms_resp.text().await?;
    assert!(llms_text.contains("# Agecon"));
    println!("[PASS] GET /llms.txt returned valid machine-readable index");

    // 4. Retrieve public business directory
    let list_resp = client
        .get(format!("{base_url}/api/agent/businesses?page=1&page_size=5"))
        .send()
        .await?;
    assert_eq!(list_resp.status(), StatusCode::OK);
    let list_json: Value = list_resp.json().await?;
    let total = list_json["total"].as_i64().unwrap_or(0);
    println!("[PASS] GET /api/agent/businesses -> total discoverable: {total}");

    // 5. If at least one discoverable business exists, test all sub-resources
    if let Some(first_id) = list_json["items"]
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|item| item["id"].as_str())
    {
        for suffix in ["", "/services", "/pricing", "/portfolio", "/faqs"] {
            let url = format!("{base_url}/api/agent/businesses/{first_id}{suffix}");
            let r = client.get(&url).send().await?;
            assert_eq!(r.status(), StatusCode::OK, "Failed GET {url}");
            println!("[PASS] GET /api/agent/businesses/{first_id}{suffix} -> 200 OK");
        }

        let schema_url = format!("{base_url}/api/directory/{first_id}/schema.json");
        let schema_resp = client.get(&schema_url).send().await?;
        assert_eq!(schema_resp.status(), StatusCode::OK);
        let schema_json: Value = schema_resp.json().await?;
        assert_eq!(schema_json["@context"], "https://schema.org");
        println!("[PASS] GET /api/directory/{first_id}/schema.json -> valid Schema.org JSON-LD");
    } else {
        println!("[INFO] No publicly discoverable businesses yet; skipped per-business sub-resource checks.");
    }

    // 6. Test directory search with non-matching query returns empty items cleanly
    let search_resp = client
        .get(format!(
            "{base_url}/api/agent/businesses?q=__nonexistent_query_xyz__"
        ))
        .send()
        .await?;
    assert_eq!(search_resp.status(), StatusCode::OK);
    let search_json: Value = search_resp.json().await?;
    assert_eq!(search_json["items"].as_array().map(|a| a.len()), Some(0));
    println!("[PASS] Empty search query handled cleanly with 0 results");

    println!("\nAll independent REST agent checks passed.");
    Ok(())
}
