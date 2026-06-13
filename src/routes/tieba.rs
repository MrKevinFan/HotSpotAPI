use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://tieba.baidu.com/hottopic/browse/topicList", Some(HashMap::from([
        ("User-Agent".to_string(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".to_string()),
    ])), None).await?;
    let items = data["data"]["bang_topic"]["topic_list"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["topic_id"], "title": v["topic_name"], "desc": v["topic_desc"].as_str().unwrap_or(""), "cover": v["topic_pic"].as_str().map(|s| json!(s)), "hot": v["discuss_num"].as_str().and_then(|s| s.parse::<i64>().ok()), "timestamp": v["create_time"].as_str().and_then(|s| get_time(s)), "url": v["topic_url"], "mobileUrl": v["topic_url"]})
    }).collect();
    Ok(list)
}
