use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

fn parse_ghxi_date(s: &str) -> Option<i64> {
    let s = s.trim();
    let re = regex::Regex::new(r"^(\d+)\s*(秒|分钟|小时|天|周|月|年)前$").unwrap();
    if let Some(caps) = re.captures(s) {
        let num: i64 = caps[1].parse().ok()?;
        let unit = &caps[2];
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as i64;
        let ms = match unit.as_ref() {
            "秒" => num * 1000,
            "分钟" => num * 60 * 1000,
            "小时" => num * 60 * 60 * 1000,
            "天" => num * 24 * 60 * 60 * 1000,
            "周" => num * 7 * 24 * 60 * 60 * 1000,
            "月" => num * 30 * 24 * 60 * 60 * 1000,
            "年" => num * 365 * 24 * 60 * 60 * 1000,
            _ => return None,
        };
        return Some(now - ms);
    }
    crate::utils::time::get_time(s)
}

pub async fn collect() -> AppResult<Vec<Value>> {
    let r = fetcher::get_text("https://www.ghxi.com/category/all", None).await?;
    let re = regex::Regex::new(r#"(?s)<li>.*?<a href="([^"]+)"[^>]*>(.*?)</a>.*?class="item-excerpt"[^>]*>(.*?)</div>.*?class="date"[^>]*>(.*?)</span>"#).unwrap();
    let list: Vec<Value> = re.captures_iter(&r).map(|c| {
        json!({"id": &c[1], "title": c[2].trim(), "desc": c[3].trim(), "timestamp": parse_ghxi_date(c[4].trim()), "url": &c[1], "mobileUrl": &c[1]})
    }).collect();
    Ok(list)
}
