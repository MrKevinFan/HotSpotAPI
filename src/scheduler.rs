use std::io::Write;
use std::sync::Arc;
use tokio::time::{interval, Duration};
use futures::stream::{FuturesUnordered, StreamExt};
use crate::config::{Config, CONFIG};
use crate::db::Database;
use crate::models::Platform;
use crate::routes;
use serde_json::Value;

const MAX_PARALLEL: usize = 10;

pub async fn start_scheduler(db: Arc<Database>) {
    if !CONFIG.schedule.enabled {
        tracing::info!("Scheduler disabled");
        return;
    }

    let interval_secs = CONFIG.schedule.interval_seconds;
    tracing::info!("Scheduler enabled, interval: {}s, limit: {}, parallel: {}", interval_secs, CONFIG.schedule.limit, MAX_PARALLEL);

    let db_clone = db.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let mut ticker = interval(Duration::from_secs(interval_secs));
        loop {
            ticker.tick().await;
            if let Err(e) = collect_all(&db_clone).await {
                tracing::error!("Scheduler cycle failed: {}", e);
            }
        }
    });

    tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(86400));
        loop {
            ticker.tick().await;
            match db.cleanup_old_data() {
                Ok(n) => {
                    if n > 0 {
                        tracing::info!("已清理 {} 条过期数据", n);
                    }
                }
                Err(e) => tracing::error!("数据清理失败: {}", e),
            }
        }
    });
}

struct CollectResult {
    platform: String,
    title: String,
    items: Result<Vec<Value>, String>,
}

async fn collect_all(db: &Database) -> Result<(), Box<dyn std::error::Error>> {
    let platforms = db.get_enabled_platforms()?;
    let limit = CONFIG.schedule.limit;

    let mut futures: FuturesUnordered<_> = platforms.iter()
        .map(|p| {
            let name = p.name.clone();
            let title = p.title.clone();
            async move {
                match routes::get_collector(&name) {
                    Some(collector) => CollectResult {
                        platform: name.clone(),
                        title,
                        items: collector().await.map_err(|e| e.to_string()),
                    },
                    None => CollectResult {
                        platform: name.clone(),
                        title,
                        items: Err("未注册采集器".into()),
                    },
                }
            }
        })
        .collect();

    let mut active = 0;
    let mut success_count = 0;
    let mut error_count = 0;
    let mut total_items = 0;
    let mut total_stored = 0;

    while let Some(result) = futures.next().await {
        let CollectResult { platform, title, items } = result;

        match items {
            Ok(data) => {
                match db.insert_items(&platform, &data, limit) {
                    Ok(stored) => {
                        total_items += data.len();
                        total_stored += stored;
                        success_count += 1;
                    }
                    Err(e) => {
                        tracing::error!("[{}] 存储失败: {}", platform, e);
                        error_count += 1;
                    }
                }
            }
            Err(e) => {
                error_count += 1;
                log_collection_error(&platform, &e);
            }
        }
        active += 1;

        if active % 10 == 0 {
            tracing::info!("进度 {}/{}, 已采集 {} 条, 存储 {} 条",
                          active, platforms.len(), total_items, total_stored);
        }
    }

    tracing::info!(
        "本轮完成: 成功 {} 个, 失败 {} 个, 平台总数 {} 个, 采集 {} 条, 存储 {} 条",
        success_count, error_count, platforms.len(), total_items, total_stored
    );
    Ok(())
}

/// 将采集错误写入 log/collection-error.log
fn log_collection_error(platform: &str, err: &str) {
    let log_dir = Config::resolve_path("log");
    if std::fs::create_dir_all(&log_dir).is_err() { return; }
    let log_path = log_dir.join("collection-error.log");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true).append(true).open(&log_path)
    {
        writeln!(file, "[{}] [{}] 采集失败: {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), platform, err).ok();
    }
    // 截断过旧的日志（保留最近 2000 行，避免文件无限增长）
    if let Ok(content) = std::fs::read_to_string(&log_path) {
        let lines: Vec<&str> = content.lines().collect();
        if lines.len() > 2000 {
            let keep: Vec<&str> = lines[lines.len() - 2000..].to_vec();
            std::fs::write(&log_path, keep.join("\n")).ok();
        }
    }
}

pub async fn collect_platforms(db: &Database, platforms: &[Platform]) -> usize {
    let limit = CONFIG.schedule.limit;
    let mut count = 0;
    for p in platforms {
        if let Some(collector) = routes::get_collector(&p.name) {
            if let Ok(data) = collector().await {
                if let Ok(n) = db.insert_items(&p.name, &data, limit) {
                    count += n;
                }
            }
        }
    }
    count
}