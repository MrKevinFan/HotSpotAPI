use serde_json::{json, Value};
use crate::error::{AppError, AppResult};
use crate::utils::fetcher;
use std::collections::HashMap;

pub async fn collect() -> AppResult<Vec<Value>> {
    let url = "https://r.inews.qq.com/gw/event/hot_ranking_list?page_size=50";
    let text = fetcher::get_text(url, Some(HashMap::from([
        ("User-Agent".into(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".into()),
        ("Accept".into(), "application/json".into()),
    ]))).await?;

    let data: Value = serde_json::from_str(&text)
        .map_err(|e| AppError::Internal(format!("腾讯视频JSON解析失败: {}", e)))?;

    let newslist = data["idlist"].as_array()
        .and_then(|arr| arr.first())
        .and_then(|v| v["newslist"].as_array());

    let list = match newslist {
        Some(arr) if !arr.is_empty() => {
            let mut result = Vec::new();
            for (i, item) in arr.iter().enumerate() {
                let title = item["title"].as_str().unwrap_or("").to_string();
                let item_url = item["url"].as_str().or(item["short_url"].as_str()).unwrap_or("").to_string();
                let id = item["id"].as_str().unwrap_or("").to_string();

                if title.is_empty() || item_url.is_empty() {
                    continue;
                }

                let hot = item["hotEvent"]["hotScore"].as_i64()
                    .or(item["hotScore"].as_i64());

                result.push(json!({
                    "id": id,
                    "title": title,
                    "desc": null,
                    "author": item["source"].as_str().unwrap_or("腾讯视频"),
                    "cover": null,
                    "hot": hot,
                    "timestamp": null,
                    "url": item_url,
                    "mobileUrl": item_url,
                    "extra": { "source": "腾讯视频", "index": i }
                }));
            }
            result
        }
        _ => Vec::new(),
    };

    if list.is_empty() {
        Err(AppError::Internal("腾讯视频热榜未获取到数据".to_string()))
    } else {
        Ok(list)
    }
}