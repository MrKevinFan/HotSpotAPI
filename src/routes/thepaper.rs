use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://cache.thepaper.cn/contentapi/wwwIndex/rightSidebar", None::<HashMap<String, String>>, None).await?;
    let items = data["data"]["hotNews"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let id = match &v["contId"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        json!({"id": id, "title": v["name"].as_str().unwrap_or(""), "cover": v["pic"].as_str().map(|s| json!(s)), "hot": v["praiseTimes"].as_str().and_then(|s| s.parse::<i64>().ok()), "timestamp": v["pubTimeLong"].as_str().and_then(|s| get_time(s)), "url": format!("https://www.thepaper.cn/newsDetail_forward_{id}"), "mobileUrl": format!("https://www.thepaper.cn/newsDetail_forward_{id}")})
    }).collect();
    Ok(list)
}
