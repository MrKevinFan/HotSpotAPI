use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    let r = fetcher::get_value(&format!("https://gw-c.nowcoder.com/api/sparta/hot-search/top-hot-pc?size=20&_={}&t=", ts), None::<HashMap<String, String>>, None).await?;
    let items = r["data"]["result"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let item_type = v["type"].as_i64().unwrap_or(0);
        let (id, url) = if item_type == 74 {
            let uid = match &v["uuid"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
            (uid.clone(), format!("https://www.nowcoder.com/feed/main/detail/{}", uid))
        } else {
            let nid = match &v["id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
            (nid.clone(), format!("https://www.nowcoder.com/discuss/{}", nid))
        };
        json!({"id": id, "title": v["title"].as_str().unwrap_or(""), "url": url, "mobileUrl": url})
    }).collect();
    Ok(list)
}
