use serde_json::{json, Value};
use crate::error::{AppError, AppResult};
use crate::utils::fetcher;
use std::collections::HashMap;

pub async fn collect() -> AppResult<Vec<Value>> {
    // 搜狐视频首页 - 提取视频链接和标题
    // 注：tv.sohu.com 使用 GBK 编码，已在 fetcher 中自动处理
    let html = fetcher::get_text("https://tv.sohu.com/", Some(HashMap::from([
        ("User-Agent".into(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".into()),
        ("Accept-Language".into(), "zh-CN,zh;q=0.9".into()),
    ]))).await?;

    // 使用 tv.sohu.com/v/ 模式获取真实视频页面
    let articles = fetcher::extract_articles(&html, "tv.sohu.com/v/", "https://tv.sohu.com", 100);

    // 如果 v/ 模式没找到，回退到 sohu.com 上的 .shtml 页面
    let articles = if articles.len() < 10 {
        fetcher::extract_articles_filtered(&html, "sohu.com", ".shtml", "https://tv.sohu.com", 100)
    } else {
        articles
    };

    if articles.is_empty() {
        return Err(AppError::Internal("搜狐视频热榜未获取到数据".to_string()));
    }

    let list: Vec<Value> = articles.iter().enumerate().map(|(i, (title, url))| {
        let id = url.split('/').last().unwrap_or("").to_string();
        json!({
            "id": id,
            "title": title,
            "desc": null,
            "author": "搜狐视频",
            "cover": null,
            "hot": null,
            "timestamp": null,
            "url": url,
            "mobileUrl": url,
            "extra": { "source": "搜狐视频", "index": i }
        })
    }).collect();

    if list.is_empty() {
        Err(AppError::Internal("搜狐视频热榜未获取到数据".to_string()))
    } else {
        Ok(list)
    }
}