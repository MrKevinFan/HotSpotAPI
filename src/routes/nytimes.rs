use serde_json::{json, Value};

use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_text("https://cn.nytimes.com/rss/", None).await?;
    let items = crate::utils::rss::parse_rss(&r).await.map_err(|e| crate::error::AppError::Parse(e))?;
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v.guid.as_deref().unwrap_or(""), "title": v.title.as_deref().unwrap_or(""), "desc": v.content.as_deref().unwrap_or(""), "author": v.author.as_deref().unwrap_or(""), "hot": null, "timestamp": v.pub_date, "url": v.link.as_deref().unwrap_or(""), "mobileUrl": v.link.as_deref().unwrap_or("")})
    }).collect();
    Ok(list)
}
