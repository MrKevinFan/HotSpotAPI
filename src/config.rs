use std::fs;
use std::path::{Path, PathBuf};
use once_cell::sync::Lazy;
use serde::Deserialize;

/// 全局配置实例
pub static CONFIG: Lazy<Config> = Lazy::new(Config::load);

/// 程序运行目录（可执行文件所在目录）
pub static EXE_DIR: Lazy<PathBuf> = Lazy::new(|| {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| std::env::current_dir().unwrap())
});

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub schedule: ScheduleConfig,
    pub output: OutputConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub disallow_robot: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub path: String,
    pub retention_days: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ScheduleConfig {
    pub enabled: bool,
    pub interval_seconds: u64,
    pub limit: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OutputConfig {
    pub default_format: String,
    pub rss_enabled: Option<bool>,
}

impl Config {
    /// 加载配置文件，搜索顺序：
    /// 1. exe 所在目录（如 target/release/）
    /// 2. exe 的父目录（如 target/）
    /// 3. exe 的祖父目录（如项目根目录，编译后 config.toml 在项目根目录）
    /// 4. 当前工作目录
    pub fn load() -> Self {
        let exe_dir = EXE_DIR.as_path();
        let mut config_paths = Vec::new();
        config_paths.push(exe_dir.join("config.toml"));
        config_paths.push(exe_dir.join("dailyhot.toml"));
        // 向上查找两级（兼容 target/release/ 和 target/debug/ 场景）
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
                return toml::from_str(&content).expect("Failed to parse config file");
            }
        }

        panic!("No config file found. Place config.toml next to the executable or in current directory.");
    }

    /// 将配置中的相对路径解析为基于 exe 目录的绝对路径
    pub fn resolve_path(relative: &str) -> PathBuf {
        let p = Path::new(relative);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            EXE_DIR.join(relative)
        }
    }
}
