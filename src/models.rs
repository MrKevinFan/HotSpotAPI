use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 数据库中存储的热点话题条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotItem {
    pub id: i64,
    pub platform: String,
    pub item_id: String,
    pub title: String,
    pub description: Option<String>,
    pub link: Option<String>,
    pub mobile_link: Option<String>,
    pub hot_score: Option<i64>,
    pub author: Option<String>,
    pub cover: Option<String>,
    pub extra: Option<Value>,
    pub pub_date: Option<i64>,
    pub created_at: String,
}

/// 采集平台配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Platform {
    pub id: i64,
    pub name: String,
    pub title: String,
    pub category: String,
    pub link: String,
    pub description: Option<String>,
    pub enabled: bool,
    pub subscribed: bool,
}

/// API 统一响应
#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub code: u16,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
}