use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_text("https://news.ycombinator.com/", None).await?;
    let re = regex::Regex::new(r#"<tr class='athing' id='(\d+)'>.*?<span class="titleline"><a[^>]*>([^<]+)</a>"#).unwrap();
    let list = re.captures_iter(&data).map(|c| {
        let id = &c[1];
        json!({"id": id, "title": c[2].trim(), "hot": null, "timestamp": null, "url": format!("https://news.ycombinator.com/item?id={}", id), "mobileUrl": format!("https://news.ycombinator.com/item?id={}", id)})
    }).collect();
    Ok(list)
}
