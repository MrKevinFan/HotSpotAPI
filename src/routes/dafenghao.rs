use serde_json::{json, Value};
use crate::error::{AppError, AppResult};
use crate::utils::fetcher;
use std::collections::HashMap;

pub async fn collect() -> AppResult<Vec<Value>> {
    // 凤凰网首页 - 获取文章列表
    let html = fetcher::get_text("https://www.ifeng.com/", Some(HashMap::from([
        ("User-Agent".into(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".into()),
        ("Accept-Language".into(), "zh-CN,zh;q=0.9".into()),
    ]))).await?;

    let articles = fetcher::extract_articles(&html, "ifeng.com/c/", "https://www.ifeng.com", 100);

    if articles.is_empty() {
        return Err(AppError::Internal("大风号热榜未获取到数据".to_string()));
    }

    let list: Vec<Value> = articles.iter().enumerate().map(|(i, (title, url))| {
        // id从URL提取
        let id = url.rsplit('/').next().unwrap_or("").to_string();
        json!({
            "id": id,
            "title": title,
            "desc": null,
            "author": "凤凰网",
            "cover": null,
            "hot": null,
            "timestamp": null,
            "url": url,
            "mobileUrl": url,
            "extra": { "source": "大风号", "index": i }
        })
    }).collect();

    if list.is_empty() {
        Err(AppError::Internal("大风号热榜未获取到数据".to_string()))
    } else {
        Ok(list)
    }
}