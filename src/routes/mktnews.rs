use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;
use super::h;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://api.mktnews.net/api/flash?type=0&limit=50", Some(h(&[("Origin", "https://mktnews.net"), ("Referer", "https://mktnews.net/")])), None).await?;
    let mut items = r["data"].as_array().cloned().unwrap_or_default();
    items.sort_by(|a, b| b["time"].as_str().unwrap_or("").cmp(&a["time"].as_str().unwrap_or("")));
    let re = regex::Regex::new(r"^【([^】]*)】(.*)$").unwrap();
    let list: Vec<Value> = items.iter().map(|v| {
        let content = v["data"]["content"].as_str().unwrap_or("");
        let title = v["data"]["title"].as_str().filter(|s| !s.is_empty()).map(|s| s.to_string()).unwrap_or_else(|| {
            re.captures(content).map(|c| c[1].to_string()).unwrap_or_else(|| content.to_string())
        });
        let mid = match &v["id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        json!({"id": mid, "title": title, "desc": content, "timestamp": v["time"].as_str().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok().map(|dt| dt.timestamp_millis())), "url": format!("https://mktnews.net/flashDetail.html?id={}", mid), "mobileUrl": format!("https://mktnews.net/flashDetail.html?id={}", mid)})
    }).collect();
    Ok(list)
}
