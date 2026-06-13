use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;
use crate::utils::num::parse_chinese_number;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://newsapp.sina.cn/api/hotlist?newsId=HB-1-snhs%2Ftop_news_list-all", None::<HashMap<String, String>>, None).await?;
    let items = r["data"]["hotList"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let hot = v["info"]["hotValue"].as_str().map(|s| json!(parse_chinese_number(s)));
        json!({"id": v["base"]["base"]["uniqueId"], "title": v["info"]["title"], "hot": hot, "url": v["base"]["base"]["url"], "mobileUrl": v["base"]["base"]["url"]})
    }).collect();
    Ok(list)
}
