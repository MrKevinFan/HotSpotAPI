use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://apps.game.qq.com/cmc/zmMcnTargetContentList?r0=json&page=1&num=30&target=24&source=web_pc", None::<HashMap<String, String>>, None).await?;
    let items = r["data"]["result"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let doc_id = match &v["iDocID"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        json!({"id": doc_id, "title": v["sTitle"], "cover": format!("https:{}", v["sIMG"].as_str().unwrap_or("")), "author": v["sAuthor"], "hot": v["iTotalPlay"].as_str().and_then(|s| s.parse::<i64>().ok()), "timestamp": v["sCreated"].as_str().and_then(|s| get_time(s)), "url": format!("https://lol.qq.com/news/detail.shtml?docid={}", doc_id), "mobileUrl": format!("https://lol.qq.com/news/detail.shtml?docid={}", doc_id)})
    }).collect();
    Ok(list)
}
