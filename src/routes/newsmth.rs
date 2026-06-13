use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://wap.newsmth.net/wap/api/hot/global", None::<HashMap<String, String>>, None).await?;
    let items = r["data"]["topics"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let article = &v["article"];
        let topic_id = match &article["topicId"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        json!({"id": v["firstArticleId"], "title": article["subject"], "desc": article["body"], "author": article["account"]["name"], "timestamp": article["postTime"].as_str().and_then(|s| get_time(s)), "url": format!("https://wap.newsmth.net/article/{}", topic_id), "mobileUrl": format!("https://wap.newsmth.net/article/{}", topic_id)})
    }).collect();
    Ok(list)
}
