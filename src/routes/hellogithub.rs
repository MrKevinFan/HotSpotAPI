use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://abroad.hellogithub.com/v1/?sort_by=featured&tid=&page=1", None, None).await?;
    let list = data["data"].as_array().cloned().unwrap_or_default().iter().map(|v| {
        let item_id = match &v["item_id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        json!({"id": item_id, "title": v["title"], "desc": v["summary"], "author": v["author"], "hot": v["clicks_total"].as_i64(), "timestamp": v["updated_at"].as_str().and_then(|s| get_time(s)), "url": format!("https://hellogithub.com/repository/{}", item_id), "mobileUrl": format!("https://hellogithub.com/repository/{}", item_id)})
    }).collect();
    Ok(list)
}
