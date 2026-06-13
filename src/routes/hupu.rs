use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://m.hupu.com/api/v2/bbs/topicThreads?topicId=1&page=1", None, None).await?;
    let items = data["data"]["topicThreads"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["tid"], "title": v["title"], "desc": null, "cover": null, "author": v["username"].as_str(), "hot": v["replies"].as_i64(), "timestamp": null, "url": format!("https://bbs.hupu.com/{}.html", v["tid"]), "mobileUrl": v["url"]})
    }).collect();
    Ok(list)
}
