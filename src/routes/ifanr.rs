use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://sso.ifanr.com/api/v5/wp/buzz/?limit=20&offset=0", None, None).await?;
    let list = data["objects"].as_array().cloned().unwrap_or_default().iter().map(|v| {
        let hot = if v["like_count"].as_i64().unwrap_or(0) > 0 { v["like_count"].as_i64() } else { v["comment_count"].as_i64() };
        let post_id = match &v["post_id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        let url = v["buzz_original_url"].as_str().map(|s| s.to_string()).unwrap_or_else(|| format!("https://www.ifanr.com/{}", post_id));
        json!({"id": v["id"], "title": v["post_title"], "desc": v["post_content"], "hot": hot, "timestamp": v["created_at"].as_str().and_then(|s| get_time(s)), "url": url, "mobileUrl": url})
    }).collect();
    Ok(list)
}
