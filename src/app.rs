use std::sync::Arc;
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    response::{Html, IntoResponse},
    routing::{delete, get, put},
};
use serde::Deserialize;
use serde_json::{json, Value};
use tower_http::cors::{Any, CorsLayer};
use tower_http::compression::CompressionLayer;

use crate::config::Config;
use crate::db::Database;
use crate::error::{AppError, AppResult};
use crate::routes;

pub fn create_app(db: Arc<Database>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/", get(home))
        .route("/robots.txt", get(robots_txt))
        .nest("/api", api_routes())
        .layer(cors)
        .layer(CompressionLayer::new())
        .with_state(db)
}

fn api_routes() -> Router<Arc<Database>> {
    Router::new()
        .route("/docs", get(swagger_ui))
        .route("/openapi.json", get(openapi_json))
        .route("/platform", get(list_platforms))
        .route("/platform/subscribed", get(list_subscribed_platforms))
        .route("/platform/{name}", get(get_platform).put(update_platform))
        .route("/subscribe", put(subscribe_platforms).delete(unsubscribe_platforms))
        .route("/config/schedule", get(get_schedule_config).put(update_schedule_config))
        .route("/collect/{name}", get(collect_platform))
        .route("/topic/export", get(export_topics))
        .route("/topic", get(list_topics))
        .route("/topic/{id}", get(get_topic).delete(delete_topic))
}

// ===================== 首页 & Robots =====================

async fn home() -> impl IntoResponse {
    Html(include_str!("../public/index.html"))
}

async fn robots_txt() -> impl IntoResponse {
    if Config::current_server().disallow_robot.unwrap_or(true) {
        "User-agent: *\nDisallow: /".into_response()
    } else {
        "User-agent: *\nAllow: /".into_response()
    }
}

// ===================== 平台管理 =====================

async fn list_platforms(
    State(db): State<Arc<Database>>,
) -> AppResult<Json<Value>> {
    let platforms = db.get_all_platforms()?;
    Ok(Json(json!({
        "code": 0,
        "message": "success",
        "data": platforms,
    })))
}

async fn get_platform(
    State(db): State<Arc<Database>>,
    Path(name): Path<String>,
) -> AppResult<Json<Value>> {
    let platform = db.get_platform(&name)?
        .ok_or_else(|| AppError::NotFound(format!("Platform not found: {}", name)))?;
    Ok(Json(json!({
        "code": 0,
        "message": "success",
        "data": platform,
    })))
}

async fn list_subscribed_platforms(
    State(db): State<Arc<Database>>,
) -> AppResult<Json<Value>> {
    let platforms = db.get_subscribed_platforms()?;
    Ok(Json(json!({
        "code": 0,
        "message": "success",
        "data": platforms,
        "total": platforms.len(),
    })))
}

#[derive(Deserialize)]
struct UpdatePlatformReq {
    title: Option<String>,
    category: Option<String>,
    link: Option<String>,
    description: Option<String>,
    enabled: Option<bool>,
}

async fn update_platform(
    State(db): State<Arc<Database>>,
    Path(name): Path<String>,
    Json(body): Json<UpdatePlatformReq>,
) -> AppResult<Json<Value>> {
    db.update_platform(
        &name,
        body.title.as_deref(),
        body.category.as_deref(),
        body.link.as_deref(),
        body.description.as_deref(),
        body.enabled,
    )?;
    let platform = db.get_platform(&name)?
        .ok_or_else(|| AppError::NotFound(format!("Platform not found: {}", name)))?;
    Ok(Json(json!({
        "code": 0,
        "message": "Platform updated",
        "data": platform,
    })))
}

#[derive(Deserialize)]
struct SubscribeReq {
    platforms: Vec<String>,
}

async fn subscribe_platforms(
    State(db): State<Arc<Database>>,
    Json(body): Json<SubscribeReq>,
) -> AppResult<Json<Value>> {
    let names: Vec<String> = body.platforms.iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    if names.is_empty() {
        return Err(AppError::BadRequest("platforms list cannot be empty".into()));
    }
    let updated = db.batch_set_subscribed(&names, true)?;
    Ok(Json(json!({
        "code": 0,
        "message": format!("订阅成功"),
        "data": {
            "updated": updated,
            "total": names.len(),
            "platforms": names,
        },
    })))
}

async fn unsubscribe_platforms(
    State(db): State<Arc<Database>>,
    Json(body): Json<SubscribeReq>,
) -> AppResult<Json<Value>> {
    let names: Vec<String> = body.platforms.iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    if names.is_empty() {
        return Err(AppError::BadRequest("platforms list cannot be empty".into()));
    }
    let updated = db.batch_set_subscribed(&names, false)?;
    Ok(Json(json!({
        "code": 0,
        "message": format!("取消订阅成功"),
        "data": {
            "updated": updated,
            "total": names.len(),
            "platforms": names,
        },
    })))
}

// ===================== 配置管理 =====================

#[derive(Deserialize)]
struct UpdateScheduleReq {
    interval_seconds: u64,
    limit: Option<usize>,
}

async fn get_schedule_config() -> AppResult<Json<Value>> {
    let s = Config::current_schedule();
    Ok(Json(json!({
        "code": 0,
        "message": "success",
        "data": {
            "enabled": s.enabled,
            "interval_seconds": s.interval_seconds,
            "interval_minutes": s.interval_seconds / 60,
            "limit": s.limit,
        },
    })))
}

async fn update_schedule_config(
    Json(body): Json<UpdateScheduleReq>,
) -> AppResult<Json<Value>> {
    let limit = body.limit.unwrap_or(Config::current_schedule().limit);
    let new_schedule = Config::update_schedule(body.interval_seconds, limit)
        .map_err(|e| AppError::BadRequest(e))?;
    tracing::info!("[CONFIG] schedule updated: interval={}s, limit={}",
        new_schedule.interval_seconds, new_schedule.limit);
    Ok(Json(json!({
        "code": 0,
        "message": "配置已更新，下次采集将生效",
        "data": {
            "enabled": new_schedule.enabled,
            "interval_seconds": new_schedule.interval_seconds,
            "interval_minutes": new_schedule.interval_seconds / 60,
            "limit": new_schedule.limit,
        },
    })))
}

// ===================== 手动采集 =====================

async fn collect_platform(
    State(db): State<Arc<Database>>,
    Path(name): Path<String>,
) -> AppResult<Json<Value>> {
    let platform = db.get_platform(&name)?
        .ok_or_else(|| AppError::NotFound(format!("Platform not found: {}", name)))?;

    let collector = routes::get_collector(&name)
        .ok_or_else(|| AppError::NotFound(format!("No collector for platform: {}", name)))?;

    let items = collector().await?;
    let count = db.insert_items(&name, &items, Config::current_schedule().limit)?;

    Ok(Json(json!({
        "code": 0,
        "message": "success",
        "data": {
            "platform": platform,
            "collected": count,
            "total": items.len(),
            "items": items,
        },
    })))
}

// ===================== 话题查询 =====================

#[derive(Deserialize)]
struct TopicQuery {
    platform: Option<String>,
    /// 关键词模糊搜索（匹配 title 和 description）
    keyword: Option<String>,
    /// 排序字段：hot / hot_score（热度）、created / created_at（采集时间）、pub_date（发布时间）
    sort_by: Option<String>,
    /// 排序方向：asc（升序）、desc（降序，默认）
    sort_order: Option<String>,
    page: Option<usize>,
    page_size: Option<usize>,
}

async fn list_topics(
    State(db): State<Arc<Database>>,
    Query(q): Query<TopicQuery>,
) -> AppResult<Json<Value>> {
    let page = q.page.unwrap_or(1).max(1);
    let page_size = q.page_size.unwrap_or(30).min(100);
    let offset = (page - 1) * page_size;

    let topics = db.query_topics(
        q.platform.as_deref(),
        q.keyword.as_deref(),
        q.sort_by.as_deref(),
        q.sort_order.as_deref(),
        page_size,
        offset,
    )?;
    let total = db.count_topics(q.platform.as_deref())?;

    Ok(Json(json!({
        "code": 0,
        "message": "success",
        "data": {
            "list": topics,
            "total": total,
            "page": page,
            "page_size": page_size,
        },
    })))
}

async fn get_topic(
    State(db): State<Arc<Database>>,
    Path(id): Path<i64>,
) -> AppResult<Json<Value>> {
    let topic = db.get_topic_by_id(id)?
        .ok_or_else(|| AppError::NotFound(format!("Topic not found: {}", id)))?;
    Ok(Json(json!({
        "code": 0,
        "message": "success",
        "data": topic,
    })))
}

async fn delete_topic(
    State(db): State<Arc<Database>>,
    Path(id): Path<i64>,
) -> AppResult<Json<Value>> {
    let deleted = db.delete_topic(id)?;
    if !deleted {
        return Err(AppError::NotFound(format!("Topic not found: {}", id)));
    }
    Ok(Json(json!({
        "code": 0,
        "message": "Topic deleted",
    })))
}

async fn export_topics(
    State(db): State<Arc<Database>>,
    Query(q): Query<TopicQuery>,
) -> AppResult<Json<Value>> {
    let topics = db.export_topics(q.platform.as_deref())?;
    Ok(Json(json!({
        "code": 0,
        "message": "success",
        "count": topics.len(),
        "data": topics,
    })))
}

// ===================== Swagger UI / OpenAPI =====================

async fn swagger_ui() -> impl IntoResponse {
    Html(r#"<!DOCTYPE html>
<html lang="zh-CN">
<head><meta charset="UTF-8"><title>HotSpot API 文档</title>
<link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui.css">
</head>
<body><div id="swagger-ui"></div>
<script src="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
<script>
SwaggerUIBundle({ url: '/api/openapi.json', dom_id: '#swagger-ui', presets: [SwaggerUIBundle.presets.apis], layout: "BaseLayout" });
</script>
</body></html>"#)
}

async fn openapi_json() -> Json<Value> {
    Json(json!({
        "openapi": "3.0.3",
        "info": {
            "title": "HotSpot API",
            "description": "每日热门榜单聚合 API - Rust + SQLite 版",
            "version": "2.0.9"
        },
        "servers": [{"url": "/api", "description": "API Server"}],
        "paths": generate_openapi_paths(),
        "components": {
            "schemas": {
                "ApiResponse": {
                    "type": "object",
                    "properties": {
                        "code": {"type": "integer", "example": 0},
                        "message": {"type": "string", "example": "success"},
                        "data": {"type": "object"}
                    }
                },
                "Platform": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "integer"},
                        "name": {"type": "string"},
                        "title": {"type": "string"},
                        "category": {"type": "string"},
                        "link": {"type": "string"},
                        "description": {"type": "string", "nullable": true},
                        "enabled": {"type": "boolean"},
                        "subscribed": {"type": "boolean"}
                    }
                },
                "HotItem": {
                    "type": "object",
                    "properties": {
                        "id": {"type": "integer"},
                        "platform": {"type": "string"},
                        "item_id": {"type": "string"},
                        "title": {"type": "string"},
                        "description": {"type": "string", "nullable": true},
                        "link": {"type": "string", "nullable": true},
                        "mobile_link": {"type": "string", "nullable": true},
                        "hot_score": {"type": "integer", "nullable": true},
                        "author": {"type": "string", "nullable": true},
                        "cover": {"type": "string", "nullable": true},
                        "pub_date": {"type": "integer", "nullable": true},
                        "created_at": {"type": "string"}
                    }
                }
            }
        }
    }))
}

fn generate_openapi_paths() -> Value {
    let mut paths = serde_json::Map::new();

    paths.insert("/platform".into(), json!({
        "get": {
            "summary": "获取所有平台列表",
            "operationId": "listPlatforms",
            "responses": { "200": { "description": "平台列表" } }
        }
    }));

    paths.insert("/platform/{name}".into(), json!({
        "get": {
            "summary": "获取单个平台信息",
            "operationId": "getPlatform",
            "parameters": [{ "name": "name", "in": "path", "required": true, "schema": { "type": "string" } }],
            "responses": { "200": { "description": "平台信息" } }
        },
        "put": {
            "summary": "更新平台信息",
            "operationId": "updatePlatform",
            "parameters": [{ "name": "name", "in": "path", "required": true, "schema": { "type": "string" } }],
            "requestBody": { "content": { "application/json": { "schema": { "type": "object", "properties": {
                "title": { "type": "string" },
                "category": { "type": "string" },
                "link": { "type": "string" },
                "description": { "type": "string" },
                "enabled": { "type": "boolean" }
            } } } } },
            "responses": { "200": { "description": "更新成功" } }
        }
    }));

    paths.insert("/platform/subscribed".into(), json!({
        "get": {
            "summary": "查询已订阅的平台列表（定时采集的目标）",
            "operationId": "listSubscribedPlatforms",
            "responses": { "200": { "description": "返回已订阅平台列表及总数" } }
        }
    }));

    paths.insert("/subscribe".into(), json!({
        "put": {
            "summary": "批量订阅平台（加入定时采集列表）",
            "operationId": "subscribePlatforms",
            "requestBody": {
                "content": {
                    "application/json": {
                        "schema": {
                            "type": "object",
                            "properties": {
                                "platforms": {
                                    "type": "array",
                                    "items": { "type": "string" }
                                }
                            },
                            "required": ["platforms"]
                        }
                    }
                }
            },
            "responses": { "200": { "description": "订阅成功，返回 updated / total / platforms" } }
        },
        "delete": {
            "summary": "批量取消订阅（从定时采集列表移除）",
            "operationId": "unsubscribePlatforms",
            "requestBody": {
                "content": {
                    "application/json": {
                        "schema": {
                            "type": "object",
                            "properties": {
                                "platforms": {
                                    "type": "array",
                                    "items": { "type": "string" }
                                }
                            },
                            "required": ["platforms"]
                        }
                    }
                }
            },
            "responses": { "200": { "description": "取消订阅成功，返回 updated / total / platforms" } }
        }
    }));

    paths.insert("/config/schedule".into(), json!({
        "get": {
            "summary": "读取当前采集周期配置",
            "operationId": "getScheduleConfig",
            "responses": { "200": { "description": "返回 enabled / interval_seconds / interval_minutes / limit" } }
        },
        "put": {
            "summary": "修改采集周期与 limit（interval_seconds 必填，limit 可选）",
            "operationId": "updateScheduleConfig",
            "requestBody": {
                "content": {
                    "application/json": {
                        "schema": {
                            "type": "object",
                            "properties": {
                                "interval_seconds": { "type": "integer", "minimum": 5, "description": "采集周期秒数（>=5）" },
                                "limit": { "type": "integer", "description": "每次采集数量上限（可选）" }
                            },
                            "required": ["interval_seconds"]
                        }
                    }
                }
            },
            "responses": {
                "200": { "description": "更新成功，下次采集生效" },
                "400": { "description": "参数错误（interval_seconds 小于 5，limit 为 0）" }
            }
        }
    }));

    paths.insert("/collect/{name}".into(), json!({
        "get": {
            "summary": "手动触发采集",
            "operationId": "collectPlatform",
            "parameters": [{ "name": "name", "in": "path", "required": true, "schema": { "type": "string" } }],
            "responses": { "200": { "description": "采集结果" } }
        }
    }));

    paths.insert("/topic".into(), json!({
        "get": {
            "summary": "查询热点话题（分页）",
            "operationId": "listTopics",
            "parameters": [
                { "name": "platform", "in": "query", "schema": { "type": "string" } },
                { "name": "keyword", "in": "query", "schema": { "type": "string" } },
                { "name": "page", "in": "query", "schema": { "type": "integer", "default": 1 } },
                { "name": "page_size", "in": "query", "schema": { "type": "integer", "default": 30 } }
            ],
            "responses": { "200": { "description": "话题列表" } }
        }
    }));

    paths.insert("/topic/export".into(), json!({
        "get": {
            "summary": "导出热点话题",
            "operationId": "exportTopics",
            "parameters": [{ "name": "platform", "in": "query", "schema": { "type": "string" } }],
            "responses": { "200": { "description": "话题数据" } }
        }
    }));

    paths.insert("/topic/{id}".into(), json!({
        "get": {
            "summary": "获取话题详情",
            "operationId": "getTopic",
            "parameters": [{ "name": "id", "in": "path", "required": true, "schema": { "type": "integer" } }],
            "responses": { "200": { "description": "话题详情" } }
        },
        "delete": {
            "summary": "删除话题",
            "operationId": "deleteTopic",
            "parameters": [{ "name": "id", "in": "path", "required": true, "schema": { "type": "integer" } }],
            "responses": { "200": { "description": "删除成功" } }
        }
    }));

    Value::Object(paths)
}