use std::io::Write;
use std::sync::Arc;
use tokio::time::Duration;
use tokio::sync::Semaphore;
use crate::config::Config;
use crate::db::Database;
use crate::models::Platform;
use crate::routes;

const MAX_CONCURRENT: usize = 32;

pub async fn start_scheduler(db: Arc<Database>) {
    if !Config::current_schedule().enabled {
        tracing::info!("Scheduler disabled");
        return;
    }

    tracing::info!("Scheduler enabled, initial interval: {}s, limit: {}",
        Config::current_schedule().interval_seconds, Config::current_schedule().limit);

    let db_clone = db.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(2)).await;
        loop {
            // 每次循环重新读取 interval — 支持配置热更新
            let interval = Duration::from_secs(Config::current_schedule().interval_seconds);
            tokio::time::sleep(interval).await;
            if let Err(e) = collect_all(db_clone.clone()).await {
                tracing::error!("Scheduler cycle failed: {}", e);
            }
        }
    });

    tokio::spawn(async move {
        loop {
            // 每日清理（86400s）
            tokio::time::sleep(Duration::from_secs(86400)).await;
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
    collected: usize,
    stored: usize,
    elapsed_ms: u64,
    error: Option<String>,
}

async fn collect_all(db: Arc<Database>) -> Result<(), Box<dyn std::error::Error>> {
    let platforms = db.get_subscribed_platforms()?;
    let limit = Config::current_schedule().limit;

    if platforms.is_empty() {
        tracing::info!("没有订阅的平台，跳过本轮采集");
        return Ok(());
    }

    tracing::info!("开始采集，共 {} 个订阅平台，最大并发 {}", platforms.len(), MAX_CONCURRENT);

    let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT));
    let mut handles = Vec::with_capacity(platforms.len());

    for p in &platforms {
        let permit = semaphore.clone().acquire_owned().await.unwrap();
        let name = p.name.clone();
        let title = p.title.clone();
        let db_arc = db.clone();
        handles.push(tokio::spawn(async move {
            let _permit = permit;
            let start = std::time::Instant::now();
            let result = match routes::get_collector(&name) {
                Some(collector) => {
                    match collector().await {
                        Ok(items) => {
                            let stored = match db_arc.insert_items(&name, &items, limit) {
                                Ok(n) => n,
                                Err(e) => {
                                    tracing::error!("[{}] 存储失败: {}", title, e);
                                    0
                                }
                            };
                            CollectResult {
                                platform: name,
                                title,
                                collected: items.len(),
                                stored,
                                elapsed_ms: start.elapsed().as_millis() as u64,
                                error: None,
                            }
                        }
                        Err(e) => CollectResult {
                            platform: name,
                            title,
                            collected: 0,
                            stored: 0,
                            elapsed_ms: start.elapsed().as_millis() as u64,
                            error: Some(e.to_string()),
                        },
                    }
                }
                None => CollectResult {
                    platform: name,
                    title,
                    collected: 0,
                    stored: 0,
                    elapsed_ms: 0,
                    error: Some("未注册采集器".into()),
                },
            };
            result
        }));
    }

    let mut finished = 0usize;
    let mut success_count = 0usize;
    let mut error_count = 0usize;
    let mut total_items = 0usize;
    let mut total_stored = 0usize;
    let mut total_elapsed_ms: u64 = 0;
    let wall_time = std::time::Instant::now();

    for handle in handles {
        let result = match handle.await {
            Ok(r) => r,
            Err(e) => CollectResult {
                platform: "<join>".into(),
                title: "任务取消".into(),
                collected: 0,
                stored: 0,
                elapsed_ms: 0,
                error: Some(e.to_string()),
            },
        };
        finished += 1;

        if let Some(err) = &result.error {
            tracing::error!(
                "[{}/{}] [{}] 采集失败, 用时 {}ms, 错误: {}",
                finished, platforms.len(), result.title, result.elapsed_ms, err
            );
            log_collection_error(&result.platform, err);
            error_count += 1;
            total_elapsed_ms = total_elapsed_ms.saturating_add(result.elapsed_ms);
            continue;
        }

        total_items += result.collected;
        total_stored += result.stored;
        success_count += 1;
        total_elapsed_ms = total_elapsed_ms.saturating_add(result.elapsed_ms);

        tracing::info!(
            "[{}/{}] [{}] 采集完成, 采集 {} 条, 保存 {} 条, 用时 {}ms",
            finished, platforms.len(), result.title, result.collected, result.stored, result.elapsed_ms
        );
    }

    tracing::info!(
        "本轮完成: 成功 {} 个, 失败 {} 个, 平台总数 {} 个, 总采集 {} 条, 总保存 {} 条, 挂钟时间 {}ms ({}s)",
        success_count, error_count, platforms.len(), total_items, total_stored,
        wall_time.elapsed().as_millis() as u64, wall_time.elapsed().as_secs()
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
    let limit = Config::current_schedule().limit;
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