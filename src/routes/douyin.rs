use serde_json::{json, Value};
use crate::error::AppResult;

pub async fn collect() -> AppResult<Vec<Value>> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .cookie_store(true)
        .build()?;
    client.get("https://www.douyin.com/")
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .header("Accept", "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8")
        .header("Accept-Language", "zh-CN,zh;q=0.9")
        .send().await?;
    let resp = client.get("https://www.douyin.com/aweme/v1/web/hot/search/list/?device_platform=webapp&aid=6383&channel=channel_pc_web&detail_list=1")
        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .header("Accept", "application/json, text/plain, */*")
        .header("Accept-Language", "zh-CN,zh;q=0.9")
        .header("Referer", "https://www.douyin.com/")
        .send().await?;
    let body: Value = resp.json().await?;
    let items = body["data"]["word_list"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let sid = match &v["sentence_id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        json!({"id": sid, "title": v["word"], "hot": v["hot_value"].as_i64(), "url": format!("https://www.douyin.com/hot/{}", sid)})
    }).collect();
    Ok(list)
}
