use serde_json::{json, Value};
use chrono::Local;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let month = Local::now().format("%m").to_string();
    let day = Local::now().format("%d").to_string();
    let url = format!("https://baike.baidu.com/cms/home/eventsOnHistory/{}.json", month);
    let data = fetcher::get_value(&url, None, None).await?;
    let key = format!("{}{}", month, day);
    let list = data["data"][&month][&key].as_array().cloned().unwrap_or_default().iter().map(|v| {
        json!({"id": v["year"], "title": v["title"], "desc": v["desc"], "cover": v["pic_share"].as_str().map(|s| json!(s)), "author": v["year"].as_str(), "url": v["link"].as_str().or_else(|| v["mobileUrl"].as_str()).unwrap_or("https://baike.baidu.com/calendar"), "mobileUrl": v["mobileUrl"].as_str().or_else(|| v["link"].as_str()).unwrap_or("https://baike.baidu.com/calendar")})
    }).collect();
    Ok(list)
}
