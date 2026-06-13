use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://blog.csdn.net/phoenix/web/blog/hot-rank?page=0&pageSize=30", Some(HashMap::from([
        ("User-Agent".to_string(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".to_string()),
    ])), None).await?;
    let items = data["data"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["productId"], "title": v["articleTitle"], "cover": v["picList"][0].as_str().map(|s| json!(s)), "author": v["nickName"].as_str(), "timestamp": v["period"].as_str().and_then(|s| get_time(s)), "hot": v["hotRankScore"].as_i64(), "url": v["articleDetailUrl"], "mobileUrl": v["articleDetailUrl"]})
    }).collect();
    Ok(list)
}
