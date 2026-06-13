use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::{AppError, AppResult};
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_text("https://top.baidu.com/board?tab=realtime", Some(HashMap::from([("User-Agent".into(), "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36".into())]))).await?;
    let re = regex::Regex::new(r"<!--s-data:(.*?)-->").unwrap();
    let s_data = re.captures(&data).and_then(|c| c.get(1)).map(|m| m.as_str()).unwrap_or("{}");
    let json_obj: Value = serde_json::from_str(s_data).map_err(|e| AppError::Parse(e.to_string()))?;
    let cards = json_obj["data"]["cards"].as_array().or_else(|| json_obj["cards"].as_array()).cloned().unwrap_or_default();
    let content = cards.first().and_then(|c| c["content"].as_array()).cloned().unwrap_or_default();
    let items = if content.first().and_then(|c| c["content"].as_array()).is_some() {
        content.first().and_then(|c| c["content"].as_array()).cloned().unwrap_or_default()
    } else { content };
    let list: Vec<Value> = items.iter().map(|v| {
        let title = v["word"].as_str().or(v["title"].as_str()).unwrap_or("");
        json!({"id": v["index"].as_i64().unwrap_or(0).to_string(), "title": title, "desc": v["desc"].as_str().unwrap_or(""), "cover": v["img"].as_str().or_else(|| v["imgInfo"]["src"].as_str()).map(|s| json!(s)), "author": v["show"].as_str(), "hot": v["hotScore"].as_str().or_else(|| v["hotTag"].as_str()).and_then(|s| s.parse::<i64>().ok()), "timestamp": null, "url": format!("https://www.baidu.com/s?wd={}", urlenc(title)), "mobileUrl": v["rawUrl"].as_str().or_else(|| v["url"].as_str()).unwrap_or("")})
    }).collect();
    Ok(list)
}
fn urlenc(s: &str) -> String { s.chars().map(|c| if c.is_ascii_alphanumeric() || "-_.~".contains(c) { c.to_string() } else { format!("%{:02X}", c as u8) }).collect() }
