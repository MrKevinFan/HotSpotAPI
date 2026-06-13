use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let html = fetcher::get_text("https://www.gameres.com", None).await?;
    let re = regex::Regex::new(r#"(?s)<article class="feed-item".*?<a href="([^"]+)".*?<img src="([^"]+)".*?<h3>(.*?)</h3>.*?<div class="summary">(.*?)</div>.*?<time>(.*?)</time>"#).unwrap();
    let list: Vec<Value> = re.captures_iter(&html).map(|c| {
        json!({"id": &c[1], "title": c[3].trim(), "cover": json!(c[2].trim()), "desc": c[4].trim(), "timestamp": null, "url": &c[1], "mobileUrl": &c[1]})
    }).collect();
    Ok(list)
}
