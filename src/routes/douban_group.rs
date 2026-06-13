use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let html = fetcher::get_text("https://www.douban.com/group/explore", None).await?;
    let re = regex::Regex::new(r#"(?s)<li class="channel-item">.*?<a href="([^"]+)".*?<h3>(.*?)</h3>.*?<div class="pic-wrap">.*?<img src="([^"]+)".*?<div class="block">.*?<p>(.*?)</p>.*?<span class="pubtime">(.*?)</span>"#).unwrap();
    let list: Vec<Value> = re.captures_iter(&html).map(|c| {
        json!({"id": &c[1], "title": c[2].trim(), "cover": json!(c[3].trim()), "desc": c[4].trim(), "timestamp": get_time(c[5].trim()), "url": &c[1], "mobileUrl": &c[1]})
    }).collect();
    Ok(list)
}
