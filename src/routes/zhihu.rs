use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

static RE_ID: Lazy<Regex> = Lazy::new(|| Regex::new(r"(\d+)$").unwrap());

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://www.zhihu.com/api/v3/feed/topstory/hot-list-web?limit=20&desktop=true", None, None).await?;
    let items = data["data"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let target = &v["target"];
        let link_url = target["link"]["url"].as_str().unwrap_or("");
        let id = RE_ID.captures(link_url)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str())
            .unwrap_or(link_url);
        json!({
            "id": id,
            "title": target["title_area"]["text"].as_str().unwrap_or(""),
            "url": target["link"]["url"].as_str().unwrap_or(""),
            "extra": {
                "info": target["metrics_area"]["text"].as_str().unwrap_or(""),
                "hover": target["excerpt_area"]["text"].as_str().unwrap_or("")
            }
        })
    }).collect();
    Ok(list)
}
