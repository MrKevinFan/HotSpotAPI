use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://www.acfun.cn/rest/pc-direct/rank/channel?channelId=&rankLimit=30&rankPeriod=DAY", Some(HashMap::from([("Referer".to_string(), "https://www.acfun.cn/rank/list/".to_string())])), None).await?;
    let items = data["rankList"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        let douga_id = match &v["dougaId"] { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), _ => String::new() };
        json!({"id": douga_id, "title": v["contentTitle"], "desc": v["contentDesc"].as_str(), "cover": v["coverUrl"].as_str().map(|s| json!(s)), "author": v["userName"].as_str(), "hot": v["likeCount"].as_i64(), "timestamp": v["contributeTime"].as_i64().map(|n| get_time(&n.to_string())).flatten(), "url": format!("https://www.acfun.cn/v/ac{}", douga_id), "mobileUrl": format!("https://www.acfun.cn/v/ac{}", douga_id)})
    }).collect();
    Ok(list)
}
