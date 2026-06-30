use serde_json::{json, Value};
use crate::error::{AppError, AppResult};
use crate::utils::{fetcher, time::get_time};
use std::collections::HashMap;

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_value("https://c.m.163.com/nc/article/headline/T1348647853363/0-50.html", Some(HashMap::from([
        ("User-Agent".into(), "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36".into()),
    ])), None).await;

    let items = match &r {
        Ok(data) => {
            let mut result = Vec::new();
            for key in ["T1348647853363", "list", "articles"] {
                if let Some(arr) = data[key].as_array() {
                    result = arr.clone();
                    break;
                }
            }
            result
        },
        Err(_) => Vec::new(),
    };

    if items.is_empty() {
        return Err(AppError::Internal("网易号热榜未获取到数据".to_string()));
    }

    let list: Vec<Value> = items.iter().enumerate().map(|(i, v)| {
        let title = v["title"].as_str().unwrap_or("");
        let id = match &v["docid"] {
            Value::String(s) => s.clone(),
            _ => format!("wangyihao-{}", i),
        };
        json!({
            "id": id,
            "title": title,
            "desc": v["digest"].as_str().or(v["summary"].as_str()),
            "author": v["source"].as_str().or(v["ptime"].as_str()),
            "cover": v["imgsrc"].as_str().map(|s| json!(s)),
            "hot": v["commentCount"].as_i64(),
            "timestamp": get_time(v["ptime"].as_str().unwrap_or("")),
            "url": format!("https://news.163.com/19/0123/0/{}.html", id),
            "mobileUrl": format!("https://3g.163.com/news/article/{}.html", id),
            "extra": { "source": "网易号" }
        })
    }).collect();

    if list.is_empty() { Err(AppError::Internal("网易号热榜未获取到数据".to_string())) } else { Ok(list) }
}