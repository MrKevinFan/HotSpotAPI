use serde_json::{json, Value};
use std::collections::HashMap;

use crate::error::AppResult;
use crate::utils::fetcher;

fn extract_desc(v: &Value) -> Option<String> {
    let field_names = [
        "Desc", "Abstract", "abstract", "Summary", "summary",
        "content", "Content", "Intro", "intro",
        "description", "Description",
        "WordRaw", "word_raw", "word", "text", "Text",
    ];
    for name in field_names {
        if let Some(s) = v[name].as_str() {
            if !s.trim().is_empty() {
                return Some(s.trim().to_string());
            }
        }
    }
    if let Some(s) = v["detail"]["abstract"].as_str().or_else(|| v["Detail"]["Abstract"].as_str()) {
        if !s.trim().is_empty() {
            return Some(s.trim().to_string());
        }
    }
    if let Some(arr) = v["related_news"].as_array().or_else(|| v["RelatedNews"].as_array()) {
        if let Some(first) = arr.first() {
            if let Some(s) = first["title"].as_str().or_else(|| first["Title"].as_str()) {
                if !s.trim().is_empty() {
                    return Some(s.trim().to_string());
                }
            }
        }
    }
    None
}

pub async fn collect() -> AppResult<Vec<Value>> {
    let mut headers = HashMap::new();
    headers.insert("User-Agent".to_string(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string());

    let data = fetcher::get_value("https://www.toutiao.com/hot-event/hot-board/?origin=toutiao_pc", Some(headers), None).await?;
    let items = data["data"].as_array().cloned().unwrap_or_default();

    let list: Vec<Value> = items.iter().enumerate().map(|(i, v)| {
        let cluster_id = v["ClusterIdStr"].as_str().or_else(|| v["ClusterId"].as_str()).unwrap_or("");
        let title = v["Title"].as_str().unwrap_or("");
        let hot = v["HotValue"].as_i64()
            .or_else(|| v["HotScore"].as_i64())
            .or_else(|| v["hot"].as_i64())
            .or_else(|| v["HotValue"].as_str().and_then(|s| s.parse::<i64>().ok()));
        let desc = extract_desc(v);
        let cover = v["Image"]["url"].as_str()
            .or_else(|| v["cover"].as_str())
            .or_else(|| v["LargeImage"]["url"].as_str())
            .or_else(|| v["image"].as_str())
            .map(|s| json!(s));
        let label = v["LabelDesc"].as_str().or_else(|| v["Category"].as_str()).map(|s| s.to_string());
        let label_icon = v["LabelUri"]["url"].as_str().map(|s| s.to_string());
        let pub_date = v["PublishTime"].as_i64()
            .or_else(|| v["publish_time"].as_i64())
            .or_else(|| v["CreateTime"].as_i64());
        let url = format!("https://www.toutiao.com/trending/{}/", if cluster_id.is_empty() { "" } else { cluster_id });

        let id = if !cluster_id.is_empty() { cluster_id.to_string() } else { format!("toutiao-{}", i) };

        let mut extra = serde_json::Map::new();
        if let Some(l) = label.as_deref() { extra.insert("label".to_string(), json!(l)); }
        if let Some(icon) = label_icon.as_deref() { extra.insert("label_icon".to_string(), json!(icon)); }
        let extra_val = if extra.is_empty() { None } else { Some(Value::Object(extra)) };

        json!({
            "id": id,
            "title": title,
            "desc": desc,
            "cover": cover,
            "hot": hot,
            "timestamp": pub_date,
            "url": url,
            "mobileUrl": url,
            "extra": extra_val
        })
    }).collect();

    Ok(list)
}