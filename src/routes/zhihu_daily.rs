use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://daily.zhihu.com/api/4/news/latest", Some(HashMap::from([
        ("Referer".to_string(), "https://daily.zhihu.com/api/4/news/latest".to_string()),
        ("Host".to_string(), "daily.zhihu.com".to_string()),
    ])), None).await?;
    let items = data["stories"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().filter(|v| v["type"].as_i64() == Some(0)).map(|v| {
        json!({"id": v["id"], "title": v["title"], "cover": v["images"][0].as_str().map(|s| json!(s)), "author": v["hint"].as_str(), "hot": null, "timestamp": null, "url": v["url"], "mobileUrl": v["url"]})
    }).collect();
    Ok(list)
}
