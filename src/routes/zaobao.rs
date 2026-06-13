use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_bytes("https://www.zaochenbao.com/realtime/", Some(HashMap::from([("User-Agent".into(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".into())]))).await?;
    let (decoded, _, _) = encoding_rs::GBK.decode(&r);
    let re = regex::Regex::new(r#"(?s)<a[^>]*href="([^"]*)"[^>]*class="item"[^>]*>.*?class="eps"[^>]*>(.*?)</span>.*?class="pdt10"[^>]*>(.*?)</span>"#).unwrap();
    let mut list: Vec<Value> = re.captures_iter(&decoded).map(|c| {
        let href = c[1].trim();
        let url = format!("https://www.zaochenbao.com{}", href);
        let date_str = c[3].trim().replace("- ", " ");
        json!({"id": href, "title": c[2].trim(), "timestamp": crate::utils::time::get_time(&date_str), "url": url, "mobileUrl": url})
    }).collect();
    list.sort_by(|a, b| b["timestamp"].as_i64().unwrap_or(0).cmp(&a["timestamp"].as_i64().unwrap_or(0)));
    Ok(list)
}
