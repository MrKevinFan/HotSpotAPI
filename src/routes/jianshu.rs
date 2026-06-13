use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_text("https://www.jianshu.com/", None).await?;
    let re = regex::Regex::new(r#"(?si)<li[^>]*data-note-id="(\d+)"[^>]*>(?:\s*<a class="wrap-img"[^>]*href="([^"]*)"[^>]*>\s*<img[^>]*data-echo="([^"]*)"[^>]*>\s*</a>\s*)?.*?<a class="title"[^>]*href="([^"]*)"[^>]*>([^<]*)</a>.*?<p class="abstract">([^<]*)</p>.*?<a class="nickname"[^>]*>([^<]*)</a>"#).unwrap();
    let list = re.captures_iter(&data).map(|c| {
        json!({"id": &c[1], "title": c[5].trim(), "desc": c[6].trim(), "cover": c.get(3).map(|m| json!(m.as_str())), "author": c[7].trim(), "hot": null, "timestamp": null, "url": format!("https://www.jianshu.com{}", &c[4]), "mobileUrl": format!("https://www.jianshu.com{}", &c[4])})
    }).collect();
    Ok(list)
}
