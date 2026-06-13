use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://api-one.wallstcn.com/apiv1/content/lives?channel=global-channel&limit=30", None, None).await?;
    let items = r["data"]["items"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let title = v["title"].as_str().and_then(|s| if s.is_empty() { None } else { Some(s) }).unwrap_or(v["content_text"].as_str().unwrap_or(""));
        json!({"id": v["id"], "title": title, "timestamp": v["display_time"].as_i64().map(|t| t * 1000), "url": v["uri"].as_str().unwrap_or(""), "mobileUrl": v["uri"].as_str().unwrap_or("")})
    }).collect();
    Ok(list)
}
