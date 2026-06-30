use serde_json::{json, Value};
use crate::error::{AppError, AppResult};
use crate::utils::fetcher;
use std::collections::HashMap;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://www.dftoutiao.com/api/v2/list/recommand?size=50", Some(HashMap::from([
        ("User-Agent".into(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".into()),
    ])), None).await;

    let items = match &r {
        Ok(data) => {
            let mut result = Vec::new();
            for key in [&["data", "list"] as &[&str], &["data", "items"], &["list"]] {
                let mut cur = data;
                for k in key { cur = &cur[k]; }
                if let Some(arr) = cur.as_array() {
                    if !arr.is_empty() { result = arr.clone(); break; }
                }
            }
            result
        },
        Err(_) => Vec::new(),
    };

    if items.is_empty() {
        return Err(AppError::Internal("东方号热榜未获取到数据".to_string()));
    }

    let list: Vec<Value> = items.iter().enumerate().map(|(i, v)| {
        let title = v["title"].as_str().or(v["word"].as_str()).unwrap_or("");
        let id = match &v["id"] {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            _ => format!("dongfanghao-{}", i),
        };
        json!({
            "id": id,
            "title": title,
            "desc": v["summary"].as_str().or(v["desc"].as_str()),
            "author": v["source"].as_str().or(v["author"].as_str()),
            "cover": v["image"].as_str().or(v["cover"].as_str()).or(v["img"].as_str()).map(|s| json!(s)),
            "hot": v["hot"].as_i64().or_else(|| v["hotScore"].as_str().and_then(|s| s.parse::<i64>().ok())),
            "timestamp": v["publish_time"].as_i64().or_else(|| v["timestamp"].as_i64()),
            "url": format!("https://www.dftoutiao.com/news/{}", id),
            "mobileUrl": format!("https://m.dftoutiao.com/news/{}", id),
            "extra": { "source": "东方号" }
        })
    }).collect();

    if list.is_empty() { Err(AppError::Internal("东方号热榜未获取到数据".to_string())) } else { Ok(list) }
}