use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let mut hdrs = HashMap::new();
    hdrs.insert("Referer".to_string(), "https://movie.douban.com/".to_string());
    hdrs.insert("Accept".to_string(), "application/json, text/plain, */*".to_string());
    let r = fetcher::get_value("https://m.douban.com/rexxar/api/v2/subject/recent_hot/movie", Some(hdrs), None).await?;
    let items = r["items"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": match &v["id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() }, "title": v["title"].as_str().unwrap_or(""), "desc": v["card_subtitle"].as_str().unwrap_or(""), "url": v["url"].as_str(), "mobileUrl": v["url"].as_str()})
    }).collect();
    Ok(list)
}
