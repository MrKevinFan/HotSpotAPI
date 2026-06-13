use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;
use super::h;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://i.news.qq.com/web_backend/v2/getTagInfo?tagId=aEWqxLtdgmQ%3D", Some(h(&[("Referer", "https://news.qq.com/")])), None).await?;
    let items = r["data"]["tabs"][0]["articleList"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["id"], "title": v["title"], "desc": v["desc"].as_str().unwrap_or(""), "url": v["link_info"]["url"].as_str().unwrap_or(""), "mobileUrl": v["link_info"]["url"].as_str().unwrap_or("")})
    }).collect();
    Ok(list)
}
