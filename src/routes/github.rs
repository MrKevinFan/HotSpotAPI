use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_text("https://github.com/trending?spoken_language_code=", Some(HashMap::from([
        ("User-Agent".to_string(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".to_string()),
        ("Accept".to_string(), "text/html".to_string()),
    ]))).await?;
    let re = regex::Regex::new(r#"(?s)<article[^>]*>.*?<h2[^>]*>.*?<a[^>]*href="(/[^"]+)"[^>]*>(.*?)</a>.*?</h2>.*?<p[^>]*>(.*?)</p>.*?<a[^>]*href="[^"]*stargazers"[^>]*>(.*?)</a>"#).unwrap();
    let list: Vec<Value> = re.captures_iter(&data).map(|c| {
        let url_path = c[1].to_string();
        let title = c[2].replace('\n', "").trim().to_string();
        let desc = c[3].replace('\n', "").trim().to_string();
        let star = c[4].replace(|c: char| c.is_whitespace(), "").to_string();
        json!({
            "id": &url_path[1..],
            "title": title,
            "url": format!("https://github.com{}", url_path),
            "extra": {
                "info": format!("☆ {}", star),
                "hover": desc
            }
        })
    }).collect();
    Ok(list)
}
