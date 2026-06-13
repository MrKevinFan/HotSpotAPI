use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://www.guokr.com/beta/proxy/science_api/articles?limit=30", Some(HashMap::from([
        ("User-Agent".to_string(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".to_string()),
    ])), None).await?;
    let list = data.as_array().cloned().unwrap_or_default().iter().map(|v| {
        json!({"id": match &v["id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() }, "title": v["title"], "desc": v["summary"].as_str().unwrap_or(""), "cover": v["small_image"].as_str().map(|s| json!(s)), "author": v["author"]["nickname"].as_str(), "timestamp": v["date_modified"].as_str().and_then(|s| get_time(s)), "url": v["url"].as_str(), "mobileUrl": v["url"].as_str()})
    }).collect();
    Ok(list)
}
