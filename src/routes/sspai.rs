use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://sspai.com/api/v1/article/tag/page/get?limit=40&tag=热门文章", None, None).await?;
    let items = data["data"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["id"], "title": v["title"], "desc": v["summary"].as_str(), "cover": v["banner"].as_str().map(|s| json!(s)), "author": v["author"]["nickname"].as_str(), "hot": v["like_count"].as_i64(), "timestamp": v["released_time"].as_i64().and_then(|n| get_time(&n.to_string())), "url": format!("https://sspai.com/post/{}", v["id"]), "mobileUrl": format!("https://sspai.com/post/{}", v["id"])})
    }).collect();
    Ok(list)
}
