use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let html = fetcher::get_text("https://post.smzdm.com/hot_1/", None).await?;
    let re = regex::Regex::new(r#"<div class="z-feed-title">.*?<a href="(.*?)">(.*?)</a>"#).unwrap();
    let list: Vec<Value> = re.captures_iter(&html).map(|c| {
        json!({"id": &c[1], "title": c[2].trim(), "url": &c[1]})
    }).collect();
    Ok(list)
}
