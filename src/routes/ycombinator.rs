use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_text("https://news.ycombinator.com", None).await?;
    let athing_re = regex::Regex::new(r#"(?is)<tr class='athing' id='(\d+)'>.*?<span class="titleline"><a[^>]*>(.*?)</a>"#).unwrap();
    let score_re = regex::Regex::new(r#"<span id="score_(\d+)">(\d+)"#).unwrap();
    let scores: HashMap<String, i64> = score_re.captures_iter(&r)
        .filter_map(|c| {
            let id = c[1].to_string();
            let pts = c[2].parse::<i64>().ok()?;
            Some((id, pts))
        })
        .collect();
    let list: Vec<Value> = athing_re.captures_iter(&r).map(|c| {
        let id = c[1].to_string();
        let title = c[2].trim().to_string();
        let hot = scores.get(&id).copied();
        json!({"id": id, "title": title, "hot": hot, "url": format!("https://news.ycombinator.com/item?id={}", id), "mobileUrl": format!("https://news.ycombinator.com/item?id={}", id)})
    }).collect();
    Ok(list)
}
