use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://linux.do/latest.json?order=created", None, None).await?;
    let list = data["topic_list"]["topics"].as_array().cloned().unwrap_or_default().iter().filter(|v| {
        v["visible"].as_bool().unwrap_or(false) && !v["archived"].as_bool().unwrap_or(false) && !v["pinned"].as_bool().unwrap_or(false)
    }).map(|v| {
        let pub_date = v["created_at"].as_str().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok().map(|d| d.timestamp_millis()));
        json!({"id": v["id"], "title": v["title"], "url": format!("https://linux.do/t/topic/{}", v["id"].as_i64().unwrap_or(0)), "pubDate": pub_date})
    }).collect();
    Ok(list)
}
