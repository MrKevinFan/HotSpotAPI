use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let mut hdrs = HashMap::new();
    hdrs.insert("User-Agent".to_string(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0.0.0 Safari/537.36 aihot-skill/0.2.0 newsnow/0.0.40".to_string());
    let r = fetcher::get_value("https://aihot.virxact.com/api/public/items?mode=all&take=30", Some(hdrs), None).await?;
    let items = r["items"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().filter(|v| {
        let has_id = match &v["id"] { Value::String(s) => !s.is_empty(), Value::Number(_) => true, _ => false };
        has_id && v["title"].as_str().unwrap_or("").len() > 0 && v["url"].as_str().unwrap_or("").len() > 0
    }).map(|v| {
        let info = match (v["source"].as_str(), v["category"].as_str()) {
            (Some(s), Some(c)) if !s.is_empty() && !c.is_empty() => format!("{} · {}", s, c),
            (Some(s), _) => s.to_string(),
            (_, Some(c)) => c.to_string(),
            _ => String::new(),
        };
        let ts = match &v["publishedAt"] { Value::String(s) => Some(Value::String(s.clone())), Value::Number(n) => Some(Value::Number(n.clone())), _ => None };
        json!({"id": v["id"], "title": v["title"], "desc": v["summary"].as_str().unwrap_or(""), "extra": info, "timestamp": ts, "url": v["url"], "mobileUrl": v["url"]})
    }).collect();
    Ok(list)
}
