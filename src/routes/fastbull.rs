use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_text("https://www.fastbull.cn/cn/express-news", None).await?;
    let re = regex::Regex::new(r#"<div class="content-list news-list"[^>]*data-date="([^"]*)"[^>]*>.*?(?:data-href|data-id)="([^"]*)"[^>]*>.*?<span class="title_name">(.*?)</span>"#).unwrap();
    let mut list: Vec<Value> = re.captures_iter(&r).map(|c| {
        let title_raw = c[3].trim();
        let re_title = regex::Regex::new(r"【(.+)】").unwrap();
        let title = re_title.captures(title_raw).and_then(|m| m.get(1)).map(|m| m.as_str()).unwrap_or(title_raw);
        let final_title = if title.len() < 4 { title_raw.to_string() } else { title.to_string() };
        let href = &c[2];
        let url = if href.starts_with('/') { format!("https://www.fastbull.cn{}", href) } else { format!("https://www.fastbull.cn/cn/fastshort/{}", href) };
        json!({"id": href.to_string(), "title": final_title, "timestamp": c[1].parse::<i64>().ok(), "url": url, "mobileUrl": url})
    }).collect();
    list.sort_by(|a, b| b["timestamp"].as_i64().unwrap_or(0).cmp(&a["timestamp"].as_i64().unwrap_or(0)));
    Ok(list)
}
