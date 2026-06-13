use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let mut headers = HashMap::new();
    headers.insert("User-Agent".into(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36".into());
    headers.insert("Accept".into(), "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8".into());
    headers.insert("Accept-Language".into(), "zh-CN,zh;q=0.9".into());
    let data = fetcher::get_text("https://hostloc.com/forum.php?mod=guide&view=hot&rss=1", Some(headers)).await?;
    let items = crate::utils::rss::parse_rss(&data).await.map_err(|e| crate::error::AppError::Parse(e))?;
    let list = items.iter().map(|v| {
        json!({"id": v.guid.as_deref().unwrap_or(""), "title": v.title.as_deref().unwrap_or(""), "desc": v.content.as_deref().unwrap_or(""), "author": v.author.as_deref().unwrap_or(""), "hot": null, "timestamp": v.pub_date, "url": v.link.as_deref().unwrap_or(""), "mobileUrl": v.link.as_deref().unwrap_or("")})
    }).collect();
    Ok(list)
}
