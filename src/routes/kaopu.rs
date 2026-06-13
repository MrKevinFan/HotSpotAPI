use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_text("https://kaopu.news", None).await?;
    let re = regex::Regex::new(r#"(?s)<article>.*?<a href="(/story/[^"]+)".*?<h2>(.*?)</h2>.*?<p>(.*?)</p>.*?<span>(.*?)</span>"#).unwrap();
    let list: Vec<Value> = re.captures_iter(&r).map(|c| {
        json!({"id": &c[1], "title": c[2].trim(), "desc": c[3].trim(), "timestamp": crate::utils::time::get_time(c[4].trim()), "url": format!("https://kaopu.news{}", &c[1]), "mobileUrl": format!("https://kaopu.news{}", &c[1])})
    }).collect();
    Ok(list)
}
