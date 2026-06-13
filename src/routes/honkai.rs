use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://bbs-api-static.miyoushe.com/painter/wapi/getNewsList?client_type=4&gids=1&last_id=&page_size=20&type=1", Some(HashMap::from([
        ("User-Agent".to_string(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".to_string()),
    ])), None).await?;
    let list = data["data"]["list"].as_array().cloned().unwrap_or_default().iter().map(|v| {
        let post_id = match &v["post"]["post_id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        let cover = v["post"]["cover"].as_str().or_else(|| v["post"]["images"][0].as_str()).map(|s| json!(s));
        json!({"id": post_id, "title": v["post"]["subject"], "desc": v["post"]["content"], "cover": cover, "author": v["user"]["nickname"], "timestamp": v["post"]["created_at"].as_i64().map(|n| get_time(&n.to_string())).flatten(), "hot": v["post"]["view_status"].as_i64(), "url": format!("https://www.miyoushe.com/bh3/article/{}", post_id), "mobileUrl": format!("https://www.miyoushe.com/bh3/article/{}", post_id)})
    }).collect();
    Ok(list)
}
