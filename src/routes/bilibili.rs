use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://api.bilibili.com/x/web-interface/ranking/v2?rid=0&type=all", Some(HashMap::from([
        ("Referer".to_string(), "https://www.bilibili.com/ranking/all".to_string()),
        ("User-Agent".to_string(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".to_string()),
    ])), None).await?;
    let items = data["data"]["list"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let bvid = v["bvid"].as_str().unwrap_or("");
        let cover = v["pic"].as_str().map(|s| json!(s.replace("http://", "https://")));
        json!({"id": bvid, "title": v["title"], "desc": v["desc"], "cover": cover, "author": v["owner"]["name"], "timestamp": v["pubdate"].as_i64().map(|n| get_time(&n.to_string())).flatten(), "hot": v["stat"]["view"].as_i64(), "url": format!("https://www.bilibili.com/video/{}", bvid), "mobileUrl": format!("https://m.bilibili.com/video/{}", bvid)})
    }).collect();
    Ok(list)
}
