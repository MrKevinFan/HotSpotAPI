use std::io::Write;
use std::sync::Arc;
use tokio::time::{interval, Duration};
use crate::config::{Config, CONFIG};
use crate::db::Database;
use crate::routes;

pub async fn start_scheduler(db: Arc<Database>) {
    if !CONFIG.schedule.enabled {
        tracing::info!("Scheduler disabled");
        return;
    }

    let interval_secs = CONFIG.schedule.interval_seconds;
    tracing::info!("Scheduler enabled, interval: {}s, limit: {}", interval_secs, CONFIG.schedule.limit);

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

async fn collect_all(db: &Database) -> Result<(), Box<dyn std::error::Error>> {
    let platforms = db.get_enabled_platforms()?;
    let limit = CONFIG.schedule.limit;

    for platform in &platforms {
        let collector = match routes::get_collector(&platform.name) {
            Some(c) => c,
            None => {
                tracing::warn!("[{}] 未注册采集器", platform.name);
                continue;
            }
        };

        match collector().await {
            Ok(items) => {
                let count = db.insert_items(&platform.name, &items, limit)?;
                tracing::info!(
                    "[{}] 采集完成, 获取 {} 条, 存储 {} 条, 平台: {}",
                    platform.name, items.len(), count, platform.title
                );
            }
            Err(e) => {
                tracing::error!("[{}] 采集失败: {}", platform.name, e);
                log_collection_error(&platform.name, &e);
            }
        }
    }

    tracing::info!(
        "调度器本轮完成, 共检查 {} 个平台",
        platforms.len()
    );
    Ok(())
}

/// 将采集错误写入 log/collection-error.log（自动清理 7 天前的日志）
fn log_collection_error(platform: &str, err: &dyn std::error::Error) {
    let log_dir = Config::resolve_path("log");
    std::fs::create_dir_all(&log_dir).ok();
    let log_path = log_dir.join("collection-error.log");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true).append(true).open(&log_path)
    {
        writeln!(file, "[{}] [{}] 采集失败: {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), platform, err).ok();
    }
    // 清理超过 7 天的旧日志行（保留最近 7 天）
    if let Ok(content) = std::fs::read_to_string(&log_path) {
        let cutoff = chrono::Local::now() - chrono::Duration::days(7);
        let lines: Vec<&str> = content.lines().filter(|line| {
            if let Some(date_str) = line.trim_start().strip_prefix('[').and_then(|s| s.find(']').map(|e| &s[..e])) {
                if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(date_str, "%Y-%m-%d %H:%M:%S") {
                    return dt > cutoff.naive_local();
                }
            }
            true
        }).collect();
        if lines.len() < content.lines().count() {
            std::fs::write(&log_path, lines.join("\n")).ok();
        }
    }
}
