use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};
pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://www.yystv.cn/home/get_home_docs_by_page", None, None).await?;
    let items = r["data"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let id = match &v["id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        json!({"id": id, "title": v["title"], "cover": v["cover"].as_str().map(|s| json!(s)), "author": v["author"].as_str(), "hot": null, "timestamp": v["createtime"].as_str().and_then(|s| get_time(s)), "url": format!("https://www.yystv.cn/p/{}", id), "mobileUrl": format!("https://www.yystv.cn/p/{}", id)})
    }).collect();
    Ok(list)
}
