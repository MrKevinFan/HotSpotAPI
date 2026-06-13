use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::time::get_time;

pub async fn collect() -> AppResult<Vec<Value>> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()?;
    let resp = client.post("https://ngabbs.com/nuke.php?__lib=load_topic&__act=load_topic_reply_ladder2&opt=1&all=1")
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .form(&[("__output", "14")])
        .send().await?;
    let data: Value = resp.json().await?;
    let items = data["result"][0].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["tid"], "title": v["subject"], "author": v["author"].as_str(), "hot": v["replies"].as_str().and_then(|s| s.parse::<i64>().ok()), "timestamp": v["postdate"].as_str().and_then(|s| get_time(s)), "url": format!("https://bbs.nga.cn{}", v["tpcurl"].as_str().unwrap_or("")), "mobileUrl": format!("https://bbs.nga.cn{}", v["tpcurl"].as_str().unwrap_or(""))})
    }).collect();
    Ok(list)
}
