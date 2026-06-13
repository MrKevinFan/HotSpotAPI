use std::collections::HashMap;
use crate::error::AppResult;
use serde_json::Value;

fn build_client() -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .danger_accept_invalid_certs(false)
        .build()
}

pub async fn get_value(url: &str, headers: Option<HashMap<String, String>>, params: Option<Vec<(String, String)>>) -> AppResult<Value> {
    let client = build_client()?;
    let mut req = client.get(url).header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36");
    if let Some(h) = headers { for (k, v) in h { req = req.header(&k, &v); } }
    if let Some(p) = params { req = req.query(&p); }
    let resp = req.send().await?;
    let content_type = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let data: Value = if content_type.contains("json") { resp.json().await? } else { Value::String(resp.text().await?) };
    Ok(data)
}

pub async fn get_text(url: &str, headers: Option<HashMap<String, String>>) -> AppResult<String> {
    let client = build_client()?;
    let mut req = client.get(url).header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36");
    if let Some(h) = headers { for (k, v) in h { req = req.header(&k, &v); } }
    Ok(req.send().await?.text().await?)
}

pub async fn get_bytes(url: &str, headers: Option<HashMap<String, String>>) -> AppResult<Vec<u8>> {
    let client = build_client()?;
    let mut req = client.get(url).header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36");
    if let Some(h) = headers { for (k, v) in h { req = req.header(&k, &v); } }
    Ok(req.send().await?.bytes().await?.to_vec())
}

pub async fn post_value(url: &str, headers: Option<HashMap<String, String>>, body: Option<Value>) -> AppResult<Value> {
    let client = build_client()?;
    let mut req = client.post(url).header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36");
    if let Some(h) = headers { for (k, v) in h { req = req.header(&k, &v); } }
    if let Some(b) = body { req = req.json(&b); }
    Ok(req.send().await?.json().await?)
}
