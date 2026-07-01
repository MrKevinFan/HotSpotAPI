use serde_json::{json, Value};
use crate::error::{AppError, AppResult};
use crate::utils::fetcher;
use std::collections::HashMap;

pub async fn collect() -> AppResult<Vec<Value>> {
    let url = "https://www.toutiao.com/hot-event/hot-board/?origin=toutiao_pc";
    let text = fetcher::get_text(url, Some(HashMap::from([
        ("User-Agent".into(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".into()),
        ("Accept".into(), "application/json".into()),
    ]))).await?;

    let data: Value = serde_json::from_str(&text)
        .map_err(|e| AppError::Internal(format!("西瓜视频JSON解析失败: {}", e)))?;

    let items = data["data"].as_array().ok_or_else(||
        AppError::Internal("西瓜视频热榜未获取到数据".to_string()))?;

    if items.is_empty() {
        return Err(AppError::Internal("西瓜视频热榜未获取到数据".to_string()));
    }

    let mut list = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let title = item["Title"].as_str().unwrap_or("").to_string();
        let item_url = item["Url"].as_str().unwrap_or("").to_string();
        let id = item["ClusterIdStr"].as_str().unwrap_or("").to_string();
        let hot = item["HotValue"].as_i64();

        if title.is_empty() { continue; }

        list.push(json!({
            "id": id,
            "title": title,
            "desc": null,
            "author": "西瓜视频",
            "cover": null,
            "hot": hot,
            "timestamp": null,
            "url": item_url,
            "mobileUrl": item_url,
            "extra": { "source": "西瓜视频", "index": i }
        }));
    }

    if list.is_empty() {
        Err(AppError::Internal("西瓜视频热榜未获取到数据".to_string()))
    } else {
        Ok(list)
    }
}