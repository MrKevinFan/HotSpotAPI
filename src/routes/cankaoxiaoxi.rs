use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let r1 = fetcher::get_value("http://china.cankaoxiaoxi.com/json/channel/zhongguo/list.json", None, None).await?;
    let r2 = fetcher::get_value("http://china.cankaoxiaoxi.com/json/channel/guandian/list.json", None, None).await?;
    let r3 = fetcher::get_value("http://china.cankaoxiaoxi.com/json/channel/gj/list.json", None, None).await?;
    let mut all: Vec<Value> = Vec::new();
    for r in [r1, r2, r3] {
        if let Some(list) = r["list"].as_array() {
            for v in list {
                all.push(v["data"].clone());
            }
        }
    }
    all.sort_by(|a, b| {
        let ta = a["publishTime"].as_str().and_then(|s| get_time(s)).unwrap_or(0);
        let tb = b["publishTime"].as_str().and_then(|s| get_time(s)).unwrap_or(0);
        tb.cmp(&ta)
    });
    let list: Vec<Value> = all.iter().map(|v| {
        json!({"id": match &v["id"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() }, "title": v["title"].as_str().unwrap_or(""), "timestamp": v["publishTime"].as_str().and_then(|s| get_time(s)), "url": v["url"].as_str().unwrap_or(""), "mobileUrl": v["url"].as_str().unwrap_or("")})
    }).collect();
    Ok(list)
}
