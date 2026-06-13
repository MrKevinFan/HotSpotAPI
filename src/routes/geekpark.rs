use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://mainssl.geekpark.net/api/v2", Some(HashMap::from([
        ("User-Agent".to_string(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".to_string()),
    ])), None).await?;
    let list = data["homepage_posts"].as_array().cloned().unwrap_or_default().iter().map(|v| {
        let post = &v["post"];
        json!({"id": match &post["id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() }, "title": post["title"], "desc": post["abstract"].as_str().unwrap_or(""), "cover": post["cover_url"].as_str().map(|s| json!(s)), "author": post["authors"][0]["nickname"].as_str(), "hot": post["views"].as_i64(), "timestamp": post["published_timestamp"].as_str().and_then(|s| get_time(s)), "url": post["share_url"].as_str().or_else(|| post["url"].as_str()), "mobileUrl": post["share_url"].as_str().or_else(|| post["url"].as_str())})
    }).collect();
    Ok(list)
}
