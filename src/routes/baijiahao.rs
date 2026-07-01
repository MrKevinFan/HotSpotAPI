use serde_json::{json, Value};
use crate::error::{AppError, AppResult};
use crate::utils::fetcher;
use std::collections::HashMap;

pub async fn collect() -> AppResult<Vec<Value>> {
    let text = fetcher::get_text("https://top.baidu.com/board?tab=realtime", Some(HashMap::from([
        ("User-Agent".into(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".into()),
    ]))).await?;
    let re = regex::Regex::new(r"<!--s-data:(.*?)-->").unwrap();
    let s_data = re.captures(&text).and_then(|c| c.get(1)).map(|m| m.as_str()).unwrap_or("{}");
    let json_obj: Value = serde_json::from_str(s_data).map_err(|e| AppError::Parse(e.to_string()))?;
    let cards = json_obj["data"]["cards"].as_array().or_else(|| json_obj["cards"].as_array()).cloned().unwrap_or_default();
    let content = cards.first().and_then(|c| c["content"].as_array()).cloned().unwrap_or_default();
    let items = if content.first().and_then(|c| c["content"].as_array()).is_some() {
        content.first().and_then(|c| c["content"].as_array()).cloned().unwrap_or_default()
    } else { content };

    let list: Vec<Value> = items.iter().map(|v| {
        let title = v["word"].as_str().or(v["title"].as_str()).unwrap_or("");
        let id = v["index"].as_i64().map(|i| i.to_string()).unwrap_or_default();
        let hot = v["hotScore"].as_str().and_then(|s| s.parse::<i64>().ok());
        let desc = v["desc"].as_str();
        let cover = v["img"].as_str().or_else(|| v["imgInfo"]["src"].as_str()).map(|s| json!(s));
        let encoded = url::form_urlencoded::byte_serialize(title.as_bytes()).collect::<String>();
        json!({
            "id": id,
            "title": title,
            "desc": desc,
            "author": v["show"].as_str(),
            "cover": cover,
            "hot": hot,
            "timestamp": null,
            "url": format!("https://www.baidu.com/s?wd={}", encoded),
            "mobileUrl": v["rawUrl"].as_str().or_else(|| v["url"].as_str()).unwrap_or(""),
            "extra": { "source": "百家号" }
        })
    }).collect();

    if list.is_empty() { Err(AppError::Internal("百家号热榜未获取到数据".to_string())) } else { Ok(list) }
}