use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://www.toutiao.com/hot-event/hot-board/?origin=toutiao_pc", None::<HashMap<String, String>>, None).await?;
    let items = data["data"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["ClusterIdStr"], "title": v["Title"], "url": format!("https://www.toutiao.com/trending/{}/", v["ClusterIdStr"].as_str().unwrap_or("")), "extra": { "icon": v["LabelUri"]["url"].as_str() }})
    }).collect();
    Ok(list)
}
