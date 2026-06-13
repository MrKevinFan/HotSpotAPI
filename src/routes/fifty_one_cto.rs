use serde_json::{json, Value};

use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};
use super::h;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://api-media.51cto.com/index/index/recommend?page=1&page_size=50&limit_time=0&name_en=", Some(h(&[
        ("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36"),
    ])), None).await?;
    let items = r["data"]["data"]["list"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["source_id"], "title": v["title"], "cover": v["cover"].as_str().map(|s| json!(s)), "desc": v["abstract"].as_str().unwrap_or(""), "author": v["author"].as_str(), "timestamp": v["pubdate"].as_i64().map(|n| get_time(&n.to_string())).flatten(), "hot": null, "url": v["url"], "mobileUrl": v["url"]})
    }).collect();
    Ok(list)
}
