use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::{AppError, AppResult};
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_bytes("https://www.52pojie.cn/forum.php?mod=guide&view=digest&rss=1", Some(HashMap::from([("User-Agent".into(), "Mozilla/5.0 (Linux; Android 6.0) AppleWebKit/537.36".into())]))).await?;
    let (decoded, _, _) = encoding_rs::GBK.decode(&r);
    let items = crate::utils::rss::parse_rss(&decoded).await.map_err(|e| AppError::Parse(e))?;
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v.guid.as_deref().unwrap_or(""), "title": v.title.as_deref().unwrap_or(""), "desc": v.content.as_deref().unwrap_or(""), "author": v.author.as_deref().unwrap_or(""), "hot": null, "timestamp": v.pub_date, "url": v.link.as_deref().unwrap_or(""), "mobileUrl": v.link.as_deref().unwrap_or("")})
    }).collect();
    Ok(list)
}
