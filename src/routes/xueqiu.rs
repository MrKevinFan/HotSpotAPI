use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://stock.xueqiu.com/v5/stock/hot_stock/list.json?size=30&_type=10&type=10", None::<HashMap<String, String>>, None).await?;
    let items = r["data"]["items"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().filter(|v| v["ad"].as_i64() != Some(1)).map(|v| {
        let code = v["code"].as_str().unwrap_or("");
        json!({"id": code, "title": v["name"], "hot": v["percent"].as_f64(), "url": format!("https://xueqiu.com/s/{}", code), "mobileUrl": format!("https://xueqiu.com/s/{}", code)})
    }).collect();
    Ok(list)
}
