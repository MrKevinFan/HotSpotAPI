use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://api-one.wallstcn.com/apiv1/content/articles/hot?period=all", None, None).await?;
    let items = r["data"]["day_items"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["id"], "title": v["title"].as_str().unwrap_or(""), "url": v["uri"].as_str().unwrap_or(""), "mobileUrl": v["uri"].as_str().unwrap_or("")})
    }).collect();
    Ok(list)
}
