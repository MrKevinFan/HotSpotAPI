use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://opser.api.dgtle.com/v2/news/index", Some(HashMap::from([
        ("User-Agent".to_string(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".to_string()),
    ])), None).await?;
    let items = data["items"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let id = match &v["id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        json!({"id": id, "title": v["title"], "desc": v["content"].as_str().unwrap_or(""), "cover": v["cover"].as_str().map(|s| json!(s)), "author": v["from"].as_str(), "hot": v["membernum"].as_i64(), "timestamp": v["created_at"].as_str().and_then(|s| get_time(s)), "url": format!("https://www.dgtle.com/news-{}-{}.html", id, v["type"]), "mobileUrl": format!("https://m.dgtle.com/news-details/{}", id)})
    }).collect();
    Ok(list)
}
