use serde_json::{json, Value};
use crate::error::{AppError, AppResult};
use crate::utils::{fetcher, time::get_time};

pub async fn collect() -> AppResult<Vec<Value>> {
    let html = fetcher::get_text("https://news.ceic.ac.cn/speedsearch.html", None).await?;
    let re = regex::Regex::new(r"const newdata = (\[.*?\]);").unwrap();
    let json_str = re.captures(&html).and_then(|c| c.get(1)).map(|m| m.as_str()).unwrap_or("[]");
    let items: Vec<Value> = serde_json::from_str(json_str).map_err(|e| AppError::Parse(e.to_string()))?;
    let list: Vec<Value> = items.iter().map(|v| {
        json!({"id": v["NEW_DID"], "title": format!("{}发生{}级地震", v["LOCATION_C"].as_str().unwrap_or(""), v["M"].as_str().unwrap_or("")), "desc": format!("震源深度{}千米\n经度{}\n纬度{}\n地震类型{}", v["DEPTH"].as_str().unwrap_or(""), v["LNG"].as_str().unwrap_or(""), v["LAT"].as_str().unwrap_or(""), v["LOCATION_C"].as_str().unwrap_or("")), "timestamp": v["O_TIME"].as_str().and_then(|s| get_time(s)), "url": format!("https://news.ceic.ac.cn/{}.html", v["NEW_DID"].as_str().unwrap_or("")), "mobileUrl": format!("https://news.ceic.ac.cn/{}.html", v["NEW_DID"].as_str().unwrap_or(""))})
    }).collect();
    Ok(list)
}
