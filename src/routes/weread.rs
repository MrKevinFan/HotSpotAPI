use serde_json::{json, Value};

use crate::error::AppResult;
use crate::utils::fetcher;
use super::h;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://weread.qq.com/web/bookListInCategory/rising?rank=1", Some(h(&[("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64)")])), None).await?;
    let items = r["books"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let cover = v["bookInfo"]["cover"].as_str().map(|s| json!(s.replace("s_", "t9_")));
        json!({"id": v["bookInfo"]["bookId"], "title": v["bookInfo"]["title"], "author": v["bookInfo"]["author"].as_str(), "desc": v["bookInfo"]["intro"].as_str(), "cover": cover, "hot": v["readingCount"].as_i64(), "timestamp": v["bookInfo"]["publishTime"].as_str().and_then(|s| s.parse::<i64>().ok()), "url": format!("https://weread.qq.com/web/bookDetail/{}", v["bookInfo"]["bookId"].as_str().unwrap_or("")), "mobileUrl": format!("https://weread.qq.com/web/bookDetail/{}", v["bookInfo"]["bookId"].as_str().unwrap_or(""))})
    }).collect();
    Ok(list)
}
