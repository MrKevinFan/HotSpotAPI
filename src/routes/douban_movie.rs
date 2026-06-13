use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let html = fetcher::get_text("https://movie.douban.com/chart/", Some(HashMap::from([("User-Agent".to_string(), "Mozilla/5.0 (iPhone; CPU iPhone OS 15_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/15.0 Mobile/15E148 Safari/604.1".to_string())]))).await?;
    let re = regex::Regex::new(r#"(?si)<tr class="item">.*?<a class="nbg"[^>]*href="([^"]*)"[^>]*title="([^"]*)"[^>]*>\s*<img[^>]*src="([^"]*)"[^>]*>.*?<div class="pl2">.*?<a[^>]*>.*?<span style="[^"]*">([^<]*)</span>.*?</a>.*?<p[^>]*>([^<]*)</p>.*?<span class="rating_nums">([^<]*)</span>.*?<span class="pl">\((\d+)人评价\)"#).unwrap();
    let list: Vec<Value> = re.captures_iter(&html).map(|c| {
        let id = c[1].trim_end_matches('/').split('/').last().unwrap_or("");
        json!({"id": id, "title": c[2].trim(), "desc": c[5].trim(), "cover": c[3], "author": null, "hot": null, "timestamp": null, "rating": c[6], "people": c[7], "url": &c[1], "mobileUrl": &c[1]})
    }).collect();
    Ok(list)
}
