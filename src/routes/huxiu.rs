use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://moment-api.huxiu.com/web-v3/moment/feed?platform=www", Some(HashMap::from([
        ("User-Agent".to_string(), "Mozilla/5.0".to_string()),
        ("Referer".to_string(), "https://www.huxiu.com/moment/".to_string()),
    ])), None).await?;
    let items = data["data"]["moment_list"]["datalist"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let content = v["content"].as_str().unwrap_or("").replace("<br />", "\n").replace("<br/>", "\n").replace("<br>", "\n");
        let mut lines: Vec<&str> = content.split('\n').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
        let title = if lines.is_empty() { String::new() } else { lines.remove(0).trim_end_matches('。').to_string() };
        let desc = lines.join("\n");
        let moment_id = v["object_id"].as_str().unwrap_or("");
        json!({"id": moment_id, "title": title, "desc": desc, "author": v["user_info"]["username"].as_str(), "hot": v["count_info"]["agree_num"].as_i64(), "timestamp": v["publish_time"].as_str().and_then(|s| get_time(s)), "url": format!("https://www.huxiu.com/moment/{}.html", moment_id), "mobileUrl": format!("https://m.huxiu.com/moment/{}.html", moment_id)})
    }).collect();
    Ok(list)
}
