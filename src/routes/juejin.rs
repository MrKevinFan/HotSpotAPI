use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://api.juejin.cn/content_api/v1/content/article_rank?category_id=1&type=hot&spider=0", Some(HashMap::from([
        ("User-Agent".to_string(), "Mozilla/5.0".to_string()),
    ])), None).await?;
    let items = data["data"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let content = &v["content"];
        let content_id = match &content["content_id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        json!({
            "id": content_id,
            "title": content["title"].as_str().unwrap_or(""),
            "url": format!("https://juejin.cn/post/{}", content_id)
        })
    }).collect();
    Ok(list)
}
