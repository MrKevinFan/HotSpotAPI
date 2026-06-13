use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("http://www.nmc.cn/rest/findAlarm?pageNo=1&pageSize=20&signaltype=&signallevel=&province=", None::<HashMap<String, String>>, None).await?;
    let items = r["data"]["page"]["list"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["alertid"], "title": v["title"], "timestamp": v["issuetime"].as_str().and_then(|s| get_time(s)), "cover": v["pic"].as_str().map(|s| json!(s)), "url": format!("http://nmc.cn{}", v["url"].as_str().unwrap_or("")), "mobileUrl": format!("http://nmc.cn{}", v["url"].as_str().unwrap_or(""))})
    }).collect();
    Ok(list)
}
