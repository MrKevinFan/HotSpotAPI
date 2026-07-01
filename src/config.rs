use std::fs;
use std::sync::RwLock;
use std::path::{Path, PathBuf};
use once_cell::sync::{Lazy, OnceCell};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub schedule: ScheduleConfig,
    pub output: OutputConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub disallow_robot: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DatabaseConfig {
    pub path: String,
    pub retention_days: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ScheduleConfig {
    pub enabled: bool,
    pub interval_seconds: u64,
    pub limit: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OutputConfig {
    pub default_format: String,
    pub rss_enabled: Option<bool>,
}

static CONFIG_PATH_CELL: OnceCell<PathBuf> = OnceCell::new();

/// 全局配置（运行时可修改）
pub static CONFIG: Lazy<RwLock<Config>> = Lazy::new(|| RwLock::new(Config::load()));

/// 程序运行目录（可执行文件所在目录）
pub static EXE_DIR: Lazy<PathBuf> = Lazy::new(|| {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| std::env::current_dir().unwrap())
});

impl Config {
    fn load() -> Self {
        let exe_dir = EXE_DIR.as_path();
        let mut config_paths = Vec::new();
        config_paths.push(exe_dir.join("config.toml"));
        config_paths.push(exe_dir.join("dailyhot.toml"));
        if let Some(parent) = exe_dir.parent() {
            config_paths.push(parent.join("config.toml"));
            if let Some(grandparent) = parent.parent() {
                config_paths.push(grandparent.join("config.toml"));
            }
        }
        config_paths.push(PathBuf::from("config.toml"));

        for path in &config_paths {
            if path.exists() {
                let content = fs::read_to_string(path).expect("Failed to read config file");
                let cfg: Config = toml::from_str(&content).expect("Failed to parse config file");
                CONFIG_PATH_CELL.set(path.clone()).ok();
                return cfg;
            }
        }

        panic!("No config file found. Place config.toml next to the executable or in current directory.");
    }

    pub fn config_path() -> PathBuf {
        CONFIG_PATH_CELL.get().cloned().unwrap_or_else(|| PathBuf::from("config.toml"))
    }

    pub fn resolve_path(relative: &str) -> PathBuf {
        let p = Path::new(relative);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            EXE_DIR.join(relative)
        }
    }

    pub fn current_schedule() -> ScheduleConfig {
        CONFIG.read().expect("CONFIG read").schedule.clone()
    }

    pub fn current_server() -> ServerConfig {
        CONFIG.read().expect("CONFIG read").server.clone()
    }

    pub fn current_database() -> DatabaseConfig {
        CONFIG.read().expect("CONFIG read").database.clone()
    }

    pub fn current_output() -> OutputConfig {
        CONFIG.read().expect("CONFIG read").output.clone()
    }

    pub fn current() -> Config {
        CONFIG.read().expect("CONFIG read").clone()
    }

    pub fn update_schedule(interval_seconds: u64, limit: usize) -> Result<ScheduleConfig, String> {
        if interval_seconds < 5 {
            return Err("interval_seconds must be >= 5".into());
        }
        if limit == 0 {
            return Err("limit must be > 0".into());
        }

        {
            let mut cfg = CONFIG.write().expect("CONFIG write");
            cfg.schedule.interval_seconds = interval_seconds;
            cfg.schedule.limit = limit;
        }

        let new_schedule = Self::current_schedule();

        let cfg_snapshot = CONFIG.read().expect("CONFIG read").clone();
        match toml::to_string_pretty(&cfg_snapshot) {
            Ok(toml_str) => {
                let path = Self::config_path();
                if let Err(e) = fs::write(&path, toml_str) {
                    return Err(format!("Failed to write config: {}", e));
                }
            }
            Err(e) => return Err(format!("Failed to serialize config: {}", e)),
        }

        Ok(new_schedule)
    }
}