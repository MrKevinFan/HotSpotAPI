use serde_json::{json, Value};
use crate::error::{AppError, AppResult};
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_text("https://www.kuaishou.com/?isHome=1", None).await?;
    let prefix = "window.__APOLLO_STATE__=";
    let start = data.find(prefix).ok_or_else(|| AppError::Parse("APOLLO_STATE not found".into()))?;
    let slice = &data[start + prefix.len()..];
    let end = slice.find("</script>").unwrap_or(0);
    let json_str = &slice[..end].trim_end_matches(';');
    let last_brace = json_str.rfind('}').ok_or_else(|| AppError::Parse("No closing brace".into()))?;
    let v: Value = serde_json::from_str(&json_str[..=last_brace]).map_err(|e| AppError::Parse(e.to_string()))?;
    let client = &v["defaultClient"];
    let hot_rank_id = client["ROOT_QUERY"]["visionHotRank({\"page\":\"home\"})"]["id"].as_str()
        .ok_or_else(|| AppError::Parse("hotRankId not found".into()))?;
    let list = client[hot_rank_id]["items"].as_array().cloned().unwrap_or_default().iter().filter_map(|item| {
        let id = item["id"].as_str()?;
        let hot_item = client[id].as_object()?;
        if hot_item.get("tagType").and_then(|v| v.as_str()) == Some("置顶") {
            return None;
        }
        let hot_search_word = id.strip_prefix("VisionHotRankItem:").unwrap_or(id);
        let title = hot_item.get("name")?.as_str()?;
        Some(json!({
            "id": hot_search_word,
            "title": title,
            "url": format!("https://www.kuaishou.com/search/video?searchKey={}", title),
            "extra": {
                "icon": hot_item.get("iconUrl")
            }
        }))
    }).collect();
    Ok(list)
}
