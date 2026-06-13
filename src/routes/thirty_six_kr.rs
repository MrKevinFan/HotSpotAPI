use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;
use crate::utils::time::get_time;
use super::h;
use std::time::{SystemTime, UNIX_EPOCH};

pub async fn collect() -> AppResult<Vec<Value>> {
    let body = json!({
        "partner_id": "wap",
        "param": {
            "siteId": 1,
            "platformId": 2,
        },
        "timestamp": SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64,
    });
    let r = fetcher::post_value(
        "https://gateway.36kr.com/api/mis/nav/home/nav/rank/hot",
        Some(h(&[("Content-Type", "application/json; charset=utf-8")])),
        Some(body),
    ).await?;
    let list = r["data"]["hotRankList"].as_array().cloned().unwrap_or_default();
    let items: Vec<Value> = list.iter().map(|v| {
        let tm = &v["templateMaterial"];
        json!({
            "id": v["itemId"],
            "title": tm["widgetTitle"],
            "cover": tm["widgetImage"],
            "author": tm["authorName"],
            "hot": tm["statCollect"].as_i64(),
            "timestamp": v["publishTime"].as_str().and_then(|s| get_time(s)),
            "url": format!("https://www.36kr.com/p/{}", v["itemId"].as_str().unwrap_or("")),
            "mobileUrl": format!("https://m.36kr.com/p/{}", v["itemId"].as_str().unwrap_or("")),
        })
    }).collect();
    Ok(items)
}
