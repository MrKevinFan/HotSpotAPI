use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_text("https://www.producthunt.com/feed", None::<HashMap<String, String>>).await?;
    let items = crate::utils::rss::parse_rss(&r).await.map_err(crate::error::AppError::Parse)?;
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v.guid, "title": v.title, "url": v.link, "extra": { "hover": v.content_snippet }})
    }).collect();
    Ok(list)
}
