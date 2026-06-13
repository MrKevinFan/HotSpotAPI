use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_text("https://www.ithome.com/list/", None).await?;
    let re = regex::Regex::new(r#"<li>.*?<a href="(.*?)" class="t">(.*?)</a>.*?<i>(.*?)</i>"#).unwrap();
    let ads = ["神券", "优惠", "补贴", "京东"];
    let mut items: Vec<(i64, String, String)> = re.captures_iter(&data).filter_map(|c| {
        let url = c[1].to_string();
        let title = c[2].trim().to_string();
        let date_str = c[3].trim().to_string();
        if url.contains("lapin") || ads.iter().any(|k| title.contains(k)) {
            return None;
        }
        let ts = get_time(&date_str).unwrap_or(0);
        Some((ts, url, title))
    }).collect();
    items.sort_by(|a, b| b.0.cmp(&a.0));
    let list: Vec<Value> = items.iter().map(|(ts, url, title)| {
        json!({"id": url, "title": title, "url": format!("https://www.ithome.com{}", url), "timestamp": ts})
    }).collect();
    Ok(list)
}
