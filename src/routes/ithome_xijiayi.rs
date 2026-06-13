use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_text("https://www.ithome.com/zt/xijiayi", None).await?;
    let re = regex::Regex::new(r#"(?si)<li>.*?<a href="([^"]*)"[^>]*>\s*<img[^>]*data-original="([^"]*)"[^>]*>.*?<h2>([^<]*)</h2>.*?<p class="hidden-xs">([^<]*)</p>.*?<div class="editor">\s*([^<]*)\s*<span class="dot">.*?jsDateDiff\('([^']+)'\).*?<div class="comment">(\d+)"#).unwrap();
    let list: Vec<Value> = re.captures_iter(&data).map(|c| {
        let id = c[1].trim_end_matches(".htm").split('/').last().unwrap_or("").to_string();
        json!({"id": id, "title": c[3].trim(), "desc": c[4].trim(), "cover": c[2], "author": c[5].trim(), "hot": c[7].parse::<i64>().ok(), "timestamp": get_time(c[6].trim()), "url": &c[1], "mobileUrl": &c[1]})
    }).collect();
    Ok(list)
}
