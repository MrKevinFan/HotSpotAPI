use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://api-one.wallstcn.com/apiv1/content/information-flow?channel=global-channel&accept=article&limit=30", None, None).await?;
    let items = r["data"]["items"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().filter(|v| {
        v["resource_type"].as_str() != Some("theme") &&
        v["resource_type"].as_str() != Some("ad") &&
        v["resource"]["type"].as_str() != Some("live") &&
        v["resource"]["uri"].as_str().is_some()
    }).map(|v| {
        let res = &v["resource"];
        let title = res["title"].as_str().and_then(|s| if s.is_empty() { None } else { Some(s) }).unwrap_or(res["content_short"].as_str().unwrap_or(""));
        json!({"id": res["id"], "title": title, "timestamp": res["display_time"].as_i64().map(|t| t * 1000), "url": res["uri"].as_str().unwrap_or(""), "mobileUrl": res["uri"].as_str().unwrap_or("")})
    }).collect();
    Ok(list)
}
