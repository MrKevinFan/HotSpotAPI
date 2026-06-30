use serde_json::{json, Value};
use crate::error::{AppError, AppResult};
use crate::utils::fetcher;
use std::collections::HashMap;

pub async fn collect() -> AppResult<Vec<Value>> {
    // 新浪新闻首页 - 提取文章列表（使用 .shtml 过滤确保是真实文章页面）
    let html = fetcher::get_text("https://www.sina.com.cn/", Some(HashMap::from([
        ("User-Agent".into(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".into()),
        ("Accept-Language".into(), "zh-CN,zh;q=0.9".into()),
    ]))).await?;

    // 先尝试用更精确的 doc- 模式匹配真实文章
    let articles = fetcher::extract_articles_filtered(&html, "sina.com.cn/", "doc-", "https://www.sina.com.cn", 100);

    // 如果 doc- 模式不够，回退到 .shtml 模式
    let articles = if articles.len() < 20 {
        let shtml_articles = fetcher::extract_articles_filtered(&html, "sina.com.cn/", ".shtml", "https://www.sina.com.cn", 100);
        if shtml_articles.len() > articles.len() { shtml_articles } else { articles }
    } else {
        articles
    };

    if articles.is_empty() {
        return Err(AppError::Internal("新浪看点热榜未获取到数据".to_string()));
    }

    let list: Vec<Value> = articles.iter().enumerate().map(|(i, (title, url))| {
        let id = url.rsplit('/').next().unwrap_or("").to_string();
        json!({
            "id": id,
            "title": title,
            "desc": null,
            "author": "新浪看点",
            "cover": null,
            "hot": null,
            "timestamp": null,
            "url": url,
            "mobileUrl": url,
            "extra": { "source": "新浪看点", "index": i }
        })
    }).collect();

    if list.is_empty() {
        Err(AppError::Internal("新浪看点热榜未获取到数据".to_string()))
    } else {
        Ok(list)
    }
}