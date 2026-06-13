use serde_json::{json, Value};
use std::collections::HashMap;
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let url = "https://mesh.if.iqiyi.com/portal/lw/v7/channel/card/videoTab?channelName=recommend&data_source=v7_rec_sec_hot_rank_list&tempId=85&count=30&block_id=hot_ranklist&device=14a4b5ba98e790dce6dc07482447cf48&from=webapp";
    let mut hdrs = HashMap::new();
    hdrs.insert("Referer".to_string(), "https://www.iqiyi.com".to_string());
    let r = fetcher::get_value(url, Some(hdrs), None).await?;
    let items = r["items"][0]["video"][0]["data"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["entity_id"], "title": v["title"], "desc": v["desc"], "cover": v["back_image"].as_str().map(|s| json!(s)), "timestamp": crate::utils::time::get_time(v["showDate"].as_str().unwrap_or("")), "url": v["page_url"], "mobileUrl": v["page_url"]})
    }).collect();
    Ok(list)
}
