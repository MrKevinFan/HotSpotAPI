use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis();
    let url = format!("https://www.jin10.com/flash_newest.js?t={}", ts);
    let r = fetcher::get_text(&url, None).await?;
    let json_str = r.trim_start_matches("var newest = ").trim_end_matches(';').trim();
    let items: Vec<Value> = serde_json::from_str(json_str).unwrap_or_default();
    let list: Vec<Value> = items.iter().filter_map(|v| {
        let channel = v["channel"].as_array().map(|a| a.iter().any(|c| c.as_i64() == Some(5))).unwrap_or(false);
        if channel { return None; }
        let raw = v["data"]["title"].as_str().or(v["data"]["content"].as_str()).unwrap_or("").replace("</b>", "").replace("<b>", "");
        let re = regex::Regex::new(r"^【([^】]*)】(.*)$").unwrap();
        let (title, desc) = if let Some(caps) = re.captures(&raw) {
            (caps[1].to_string(), Some(caps[2].to_string()))
        } else {
            (raw.clone(), None)
        };
        let id = match &v["id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        Some(json!({"id": id, "title": title, "desc": desc, "timestamp": crate::utils::time::get_time(v["time"].as_str().unwrap_or("")), "url": format!("https://flash.jin10.com/detail/{}", id), "mobileUrl": format!("https://flash.jin10.com/detail/{}", id)}))
    }).collect();
    Ok(list)
}
