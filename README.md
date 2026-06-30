# HotSpot API

> 基于 **Rust + Axum + SQLite** 构建的每日热门榜单聚合 API

聚合微博、知乎、B站、抖音、百度等 73 个平台的热门数据，提供统一的 RESTful API 和 Swagger 文档。

---

## 目录

- [特性](#特性)
- [快速开始](#快速开始)
  - [Docker 部署（推荐）](#docker-部署推荐)
  - [手动部署](#手动部署)
- [API 文档](#api-文档)
- [配置说明](#配置说明)
- [支持平台](#支持平台)
- [项目结构](#项目结构)
- [添加新平台](#添加新平台)
- [常见问题](#常见问题)

---

## 特性

- **73 个数据源** — 覆盖社交、资讯、科技、游戏、财经、视频等类别
- **定时采集** — 内置调度器，统一间隔自动采集（默认 600s）
- **RESTful API** — 标准 JSON 响应，支持分页、搜索、排序
- **Swagger 文档** — 内置 `/api/docs` 交互式 API 文档
- **SQLite 存储** — 零依赖数据库，自动清理过期数据（默认 7 天）
- **DB 驱动配置** — 平台开关通过 API 实时控制，无需重启
- **Rust 原生性能** — 低内存占用的高并发 HTTP 服务

---

## 快速开始

### Docker 部署（推荐）

```bash
cd HotSpot

# 构建并启动
docker compose up -d

# 查看日志
docker compose logs -f
```

服务启动后访问 `http://localhost:3100`，API 文档在 `http://localhost:3100/api/docs`。

数据持久化在 `HotSpot/data/` 和 `HotSpot/log/` 目录。

### 手动部署

**前置条件：** Rust 1.85+

```bash
cd HotSpot

# 构建
cargo build --release

# 运行（二进制在 target/release/）
./target/release/hotspot-api-rust.exe
```

配置文件 `config.toml` 搜索顺序：
1. 可执行文件同目录
2. 可执行文件父目录
3. 可执行文件祖父目录
4. 当前工作目录

> 在开发阶段，可在 `HotSpot/` 目录下运行 `cargo run`，会自动读取同目录的 `config.toml`。

---

## API 文档

所有 API 均挂载在 `/api` 前缀下，Swagger 交互式文档位于 `/api/docs`。

### 平台管理

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/api/platform` | 获取所有平台列表 |
| GET | `/api/platform/{name}` | 获取单个平台信息 |
| PUT | `/api/platform/{name}` | 更新平台信息（标题、分类、开关等） |

### 数据采集

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/api/collect/{name}` | 手动触发指定平台采集 |

### 话题查询

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/api/topic` | 查询话题列表（支持分页/搜索/排序/平台过滤） |
| GET | `/api/topic/{id}` | 获取话题详情 |
| DELETE | `/api/topic/{id}` | 删除话题 |
| GET | `/api/topic/export` | 导出话题数据 |

**`GET /api/topic` 参数：**

| 参数 | 类型 | 说明 |
|------|------|------|
| `platform` | string | 按平台过滤 |
| `keyword` | string | 关键词模糊搜索 |
| `sort_by` | string | 排序字段：`hot`/`created_at`/`pub_date` |
| `sort_order` | string | 排序方向：`asc`/`desc` |
| `page` | integer | 页码（默认 1） |
| `page_size` | integer | 每页条数（默认 30，最大 100） |

---

## 配置说明

配置文件 `config.toml`：

```toml
[server]
host = "0.0.0.0"          # 监听地址
port = 3100                # 监听端口
disallow_robot = true      # 禁止搜索引擎爬虫

[database]
path = "data/hot_data.db"  # 数据库路径（相对 exe 目录）
retention_days = 7         # 数据保留天数

[schedule]
enabled = true             # 是否启用定时采集
interval_seconds = 600     # 采集间隔（秒）
limit = 30                 # 每次采集上限

[output]
default_format = "json"    # 默认输出格式
rss_enabled = true         # 是否启用 RSS
```

### 环境变量

| 变量 | 说明 |
|------|------|
| `RUST_LOG` | 日志级别，如 `info`、`debug`、`hotspot_api_rust=debug` |

---

## 支持平台

共 **73 个**平台。

### 📱 社交

| 平台 | 名称 |
|------|------|
| 微博热搜 | weibo |
| 微信热搜榜 | wechat |
| 知乎热榜 | zhihu |
| 百度贴吧 | tieba |
| 虎扑 | hupu |
| 简书 | jianshu |
| 水木社区 | newsmth |
| 微信读书 | weread |

### 📰 资讯

| 平台 | 名称 |
|------|------|
| 知乎日报 | zhihu_daily |
| 今日头条 | toutiao |
| 百度热搜 | baidu |
| 百家号热榜 | baijiahao |
| 企鹅号热榜 | qiehao |
| 大鱼号热榜 | dayuhao |
| 网易号热榜 | wangyihao |
| 搜狐号热榜 | sohuhao |
| QQ看点热榜 | qqkandian |
| 东方号热榜 | dongfanghao |
| 新浪看点热榜 | xinlangkandian |
| 大风号热榜 | dafenghao |
| 澎湃新闻 | thepaper |
| 果壳 | guokr |
| 历史今天 | history |
| 腾讯新闻 | qq_news |
| 新浪新闻 | sina |
| 新浪热点 | sina_news |
| 凤凰网 | ifeng |
| 参考消息 | cankaoxiaoxi |
| 腾讯新闻综合 | tencent |
| 天气预警 | weatheralarm |

### 💻 科技

| 平台 | 名称 |
|------|------|
| 掘金热榜 | juejin |
| GitHub 热门 | github |
| IT之家 | ithome |
| IT之家喜加一 | ithome_xijiayi |
| CSDN | csdn |
| 少数派 | sspai |
| 数字尾巴 | dgtle |
| 极客公园 | geekpark |
| 爱范儿 | ifanr |
| FreeBuf | freebuf |
| HelloGitHub | hellogithub |
| 51CTO | fifty_one_cto |
| 52破解 | fifty_two_pojie |
| AI 热点 | aihot |
| 果核剥壳 | ghxi |
| 牛客网 | nowcoder |
| Solidot | solidot |
| 36氪 | 36kr |
| Product Hunt | producthunt |

### 🎮 游戏

| 平台 | 名称 |
|------|------|
| NGA | ngabbs |
| 米游社 | miyoushe |
| 原神 | genshin |
| 崩坏3 | honkai |
| 崩坏星穹铁道 | starrail |
| 游戏葡萄 | gameres |
| 英雄联盟 | lol |
| 游研社 | yystv |

### 🎬 视频

| 平台 | 名称 |
|------|------|
| B站热门 | bilibili |
| 抖音热搜 | douyin |
| 秒拍号热榜 | miaopaihao |
| 腾讯视频热榜 | tengxunshipin |
| 搜狐视频热榜 | sohushipin |
| 西瓜视频热榜 | xiguashipin |
| AcFun | acfun |
| 爱奇艺 | iqiyi |
| 腾讯视频 | qqvideo |

### 💰 财经

| 平台 | 名称 |
|------|------|
| 华尔街见闻 | wallstreetcn |
| 金十数据 | jin10 |
| 华尔街见闻资讯 | wallstreetcn_news |
| 华尔街见闻热门 | wallstreetcn_hot |

### 🎭 娱乐

| 平台 | 名称 |
|------|------|
| 豆瓣电影 | douban_movie |
| 豆瓣热门电影 | douban |

---

## 项目结构

```
HotSpot/
├── Cargo.toml              # Rust 依赖配置
├── config.toml             # 服务配置
├── Dockerfile              # Docker 构建文件
├── docker-compose.yml      # Docker Compose
├── src/
│   ├── main.rs             # 入口：初始化数据库、调度器、HTTP 服务
│   ├── config.rs           # 配置加载（exe 目录自动查找）
│   ├── db.rs               # SQLite 数据库层（建表/CRUD/播种）
│   ├── app.rs              # Axum 路由 & OpenAPI 文档
│   ├── models.rs           # 数据结构定义
│   ├── error.rs            # 统一错误处理
│   ├── scheduler.rs        # 定时采集调度器 & 错误日志
│   ├── routes/
│   │   ├── mod.rs          # 采集器注册中心
│   │   ├── weibo.rs        # 各平台采集器（60+ 文件）
│   │   └── ...
│   └── utils/
│       ├── fetcher.rs      # HTTP 请求封装（带默认 User-Agent）
│       ├── time.rs         # 时间解析（含中文相对时间）
│       ├── rss.rs          # RSS 解析
│       └── num.rs          # 数字解析工具
├── public/
│   └── index.html          # 首页 HTML
├── data/                   # SQLite 数据库目录（运行时生成）
└── log/                    # 采集错误日志目录（运行时生成）
```

---

## 添加新平台

1. 在 `src/routes/` 下新建采集器文件，暴露 `pub async fn collect() -> AppResult<Vec<Value>>`：

```rust
use serde_json::{json, Value};
use crate::error::AppResult;
use crate::utils::fetcher;

pub async fn collect() -> AppResult<Vec<Value>> {
    let data = fetcher::get_value("https://api.example.com/hot", None, None).await?;
    let list = data["data"].as_array().cloned().unwrap_or_default();
    Ok(list.iter().map(|v| json!({
        "id": v["id"],
        "title": v["title"],
        "url": v["url"],
    })).collect())
}
```

2. 在 `src/routes/mod.rs` 注册：
   - 添加 `pub mod your_platform;`
   - 在 `collector_map!` 中添加 `"your_platform" => your_platform,`

3. 在 `src/db.rs` 的 `seed_platforms()` 中添加种子数据：
   ```rust
   ("your_platform", "平台名称", "category", "https://...", "平台描述", true),
   ```

4. 重新编译：`cargo build --release`

> 采集器返回的 `id` 支持字符串、数字或 null 类型，框架自动处理。

---

## 常见问题

### Q: 如何临时关闭某个平台的采集？

```bash
curl -X PUT http://localhost:3100/api/platform/xxx \
  -H "Content-Type: application/json" \
  -d '{"enabled": false}'
```

### Q: 数据存储在哪里？

默认存储在 `HotSpot/data/hot_data.db`，采集错误日志在 `HotSpot/log/collection-error.log`（自动保留 7 天）。

### Q: 为什么某些平台采集不到数据？

部分平台（如 Hacker News、HostLoc 等）可能因网络环境无法访问，可在 `config.toml` 中调整 `interval_seconds` 降低请求频率，或通过 API 禁用该平台。

---

## 免责声明

- 本项目提供的 API 仅供开发者技术研究和开发测试使用
- 获取的信息均来自公开渠道，未与任何平台建立关联或合作关系
- 本项目不对信息的准确性、可靠性、合法性作出承诺
- 本项目保留随时更改 API 的权利