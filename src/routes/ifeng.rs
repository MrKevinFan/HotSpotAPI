use serde_json::{json, Value};
use crate::error::{AppError, AppResult};
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_text("https://www.ifeng.com/", None).await?;
    let re = regex::Regex::new(r"var\s+allData\s*=\s*(\{[\s\S]*?\});").unwrap();
    let json_str = re.captures(&r).and_then(|c| c.get(1)).map(|m| m.as_str()).unwrap_or("{}");
    let json_obj: Value = serde_json::from_str(json_str).map_err(|e| AppError::Parse(e.to_string()))?;
    let items = json_obj["hotNews1"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["url"], "title": v["title"], "timestamp": crate::utils::time::get_time(v["newsTime"].as_str().unwrap_or("")), "url": v["url"], "mobileUrl": v["url"]})
    }).collect();
    Ok(list)
}
