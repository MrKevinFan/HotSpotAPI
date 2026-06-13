use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://api.coolapk.com/v6/page/dataList?url=/feed/statList?cacheExpires=300&statType=day&sortField=detailnum&title=今日热门&title=今日热门&subTitle=&page=1", None, None).await?;
    let items = data["data"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["id"], "title": v["message"], "desc": v["ttitle"].as_str(), "cover": v["tpic"].as_str().map(|s| json!(s)), "author": v["username"].as_str(), "hot": null, "timestamp": null, "url": v["shareUrl"], "mobileUrl": v["shareUrl"]})
    }).collect();
    Ok(list)
}
