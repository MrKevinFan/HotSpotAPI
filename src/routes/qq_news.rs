use serde_json::{json, Value};

use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};
use super::h;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://r.inews.qq.com/gw/event/hot_ranking_list?page_size=50", Some(h(&[
        ("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36"),
    ])), None).await?;
    let items = r["idlist"][0]["newslist"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().skip(1).map(|v| {
        json!({"id": match &v["id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() }, "title": v["title"], "desc": v["abstract"].as_str().unwrap_or(""), "cover": v["miniProShareImage"].as_str().map(|s| json!(s)), "author": v["source"].as_str(), "hot": v["hotEvent"]["hotScore"].as_i64(), "timestamp": v["timestamp"].as_str().and_then(|s| get_time(s)), "url": format!("https://new.qq.com/rain/a/{}", v["id"].as_str().unwrap_or("")), "mobileUrl": format!("https://view.inews.qq.com/k/{}", v["id"].as_str().unwrap_or(""))})
    }).collect();
    Ok(list)
}
