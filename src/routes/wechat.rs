use serde_json::{json, Value};
use std::collections::HashMap;

use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let mut headers = HashMap::new();
    headers.insert("User-Agent".to_string(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".to_string());

    let data = fetcher::get_value("https://weread.qq.com/web/bookListInCategory/rising?rank=1&maxIndex=0&count=30", Some(headers), None).await?;
    let items = data["books"].as_array().cloned().unwrap_or_default();

    let list: Vec<Value> = items.iter().enumerate().map(|(i, v)| {
        let book_id = v["bookInfo"]["bookId"].as_str().unwrap_or("");
        let title = v["bookInfo"]["title"].as_str().unwrap_or("");
        let author = v["bookInfo"]["author"].as_str().map(|s| s.to_string());
        let intro = v["bookInfo"]["intro"].as_str().map(|s| s.to_string());
        let cover = v["bookInfo"]["cover"].as_str().map(|s| json!(s.replace("s_", "t9_")));
        let hot = v["readingCount"].as_i64().or_else(|| v["readingCount"].as_str().and_then(|s| s.parse::<i64>().ok()));
        let publish_time = v["bookInfo"]["publishTime"].as_str().and_then(|s| s.parse::<i64>().ok());

        let id = if !book_id.is_empty() { book_id.to_string() } else { format!("wechat-{}", i) };
        let url = format!("https://weread.qq.com/web/bookDetail/{}", book_id);

        json!({
            "id": id,
            "title": title,
            "author": author,
            "desc": intro,
            "cover": cover,
            "hot": hot,
            "timestamp": publish_time,
            "url": url,
            "mobileUrl": url
        })
    }).collect();

    Ok(list)
}