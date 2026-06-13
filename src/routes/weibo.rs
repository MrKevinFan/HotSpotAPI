use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://weibo.com/ajax/side/hotSearch", Some(HashMap::from([
        ("Referer".to_string(), "https://weibo.com/".to_string()),
    ])), None).await?;
    let items = data["data"]["realtime"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().enumerate().map(|(i, v)| {
        let default_title = format!("热搜{}", i + 1);
        let default_id = format!("weibo-{}", i);
        let title = v["word"].as_str().or_else(|| v["word_scheme"].as_str()).unwrap_or(&default_title);
        let id = v["mid"].as_str().or_else(|| v["word_scheme"].as_str()).unwrap_or(&default_id);
        let encoded = url::form_urlencoded::byte_serialize(title.as_bytes()).collect::<String>();
        json!({"id": id, "title": title, "hot": null, "timestamp": null, "url": format!("https://s.weibo.com/weibo?q={}", encoded), "mobileUrl": format!("https://s.weibo.com/weibo?q={}", encoded)})
    }).collect();
    Ok(list)
}
