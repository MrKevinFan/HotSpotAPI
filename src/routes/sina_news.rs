use serde_json::{json, Value};

use chrono::Local;
use crate::error::{AppError, AppResult};
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let today = Local::now().format("%Y%m%d").to_string();
    let url = format!("https://top.news.sina.com.cn/ws/GetTopDataList.php?top_type=day&top_cat=www_www_all_suda_suda&top_time={}&top_show_num=50", today);
    let r = fetcher::get_text(&url, None).await?;
    let re = regex::Regex::new(r"var data = (.+?);").unwrap();
    let json_str = re.captures(&r).and_then(|c| c.get(1)).map(|m| m.as_str()).unwrap_or("{}");
    let json_obj: Value = serde_json::from_str(json_str).map_err(|e| AppError::Parse(e.to_string()))?;
    let items = json_obj["data"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["id"], "title": v["title"], "author": v["media"].as_str(), "hot": v["top_num"].as_str().and_then(|s| s.replace(",", "").parse::<f64>().ok()), "timestamp": get_time(&format!("{} {}", v["create_date"].as_str().unwrap_or(""), v["create_time"].as_str().unwrap_or(""))), "url": v["url"], "mobileUrl": v["url"]})
    }).collect();
    Ok(list)
}
