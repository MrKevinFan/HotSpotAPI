use serde_json::{json, Value};
use crate::error::{AppError, AppResult};
use crate::utils::{fetcher, time::get_time};
use std::collections::HashMap;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://r.inews.qq.com/gw/event/hot_ranking_list?page_size=50", Some(HashMap::from([
        ("User-Agent".into(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".into()),
    ])), None).await?;
    let items = r["idlist"][0]["newslist"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().skip(1).map(|v| {
        let id = match &v["id"] {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            _ => String::new(),
        };
        json!({
            "id": id,
            "title": v["title"],
            "desc": v["abstract"].as_str(),
            "author": v["source"].as_str(),
            "cover": v["miniProShareImage"].as_str().map(|s| json!(s)),
            "hot": v["hotEvent"]["hotScore"].as_i64(),
            "timestamp": v["timestamp"].as_str().and_then(|s| get_time(s)),
            "url": format!("https://new.qq.com/rain/a/{}", id),
            "mobileUrl": format!("https://view.inews.qq.com/k/{}", id),
            "extra": { "source": "企鹅号" }
        })
    }).collect();

    if list.is_empty() { Err(AppError::Internal("企鹅号热榜未获取到数据".to_string())) } else { Ok(list) }
}