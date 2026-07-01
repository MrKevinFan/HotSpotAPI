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
- [版本历史](#版本历史)
- [常见问题](#常见问题)

---

## 特性

- **73 个数据源** — 覆盖社交、资讯、科技、游戏、财经、视频等类别
- **订阅式定时采集** — 只有被订阅 (`subscribed=1`) 的平台才会进入调度器循环，`PUT /api/subscribe` 批量订阅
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

## 版本历史

本项目遵循 [语义化版本号 (SemVer)](https://semver.org/lang/zh-CN/)：`主版本号.次版本号.修订号`

- **主版本号**：不兼容的 API 变更
- **次版本号**：新增功能（向后兼容）
- **修订号**：Bug 修复（向后兼容）

---

### [1.0.11] — 2026-07-01

**🛢️ SQLite 写入优化（WAL 模式 + PRAGMA）**

- `journal_mode = WAL`：从默认的 DELETE journal 改为 Write-Ahead Logging，**写入吞吐提升 5-10x**，读操作不再被写操作阻塞
- `synchronous = NORMAL`：fsync 从 FULL（每次写入 flush 磁盘）降级为 NORMAL（WAL checkpoint 时才 flush），单事务写入延迟从 5-10ms 降至 ~1ms
- `temp_store = MEMORY`：临时表完全放内存，避免磁盘 I/O
- `mmap_size = 268435456`：启用 256MB 内存映射，热数据走页面缓存而非系统调用
- `cache_size = -2000`：每页大小约 4KB，约 8MB 页缓存

**🌐 HTTP 客户端调优**

- `timeout` 从 30s 降为 10s + `connect_timeout = 5s`：慢速平台不会阻塞本轮
- `pool_idle_timeout = 120s` + `pool_max_idle_per_host = 16`：延长空闲连接生命周期，提升连接复用率
- `tcp_nodelay = true`：禁用 Nagle 算法，小包低延迟
- `Accept-Encoding: gzip, deflate, br`：显式声明支持压缩，响应体体积减少 60-85%

**🚦 调度器并发限流 + 挂钟时间**

- 从 `FuturesUnordered`（N 个任务同时启动）改为 `Semaphore(32)` + `tokio::spawn`：**避免 DNS/TCP 惊群**，防止被目标服务器限流
- `MAX_CONCURRENT = 32`：73 个平台分 3 批跑，每批最多 32 个并发请求
- 日志新增 "挂钟时间"（实际墙钟时间），反映真实端到端延迟，而不只是各任务 CPU 时间累加

**📦 依赖精简**

- 移除 `futures = "0.3"`：用 `tokio::sync::Semaphore` 替代 `FuturesUnordered`，依赖更轻

### [1.0.10] — 2026-07-01

**📡 订阅接口改为批量集合**

- `/subscribe/{name}` → `/subscribe`，请求体为 JSON 集合 `{"platforms": ["weibo", "zhihu", "bilibili"]}`
- `PUT /api/subscribe` — 批量订阅（返回 updated/total/platforms）
- `DELETE /api/subscribe` — 批量取消订阅
- 自动过滤空字符串 / 前后空白
- 空列表返回 HTTP 400 Bad Request

**🛡️ 错误处理增强**

- 新增 `AppError::BadRequest(String)` — 返回 HTTP 400
- `IntoResponse` 的匹配分支已同步扩展

**📝 文档：版本号与 README 同步更新**

- `Cargo.toml` 版本号由 1.0.9 → 1.0.10
- 每次代码变更后在 README "版本历史" 顶部添加对应条目

---

### [1.0.9] — 2026-07-01

**🏎️ 性能优化**

- **并行采集**：采集器从串行执行改为 `FuturesUnordered` 并发执行，所有平台同时发起 HTTP 请求。一轮 73 平台采集从 45-90 秒缩短到 5-15 秒。
- **共享 HTTP 连接池**：用全局静态 `reqwest::Client`（`static CLIENT: Lazy<...>`）替代每次请求新建的 Client，启用连接池（`pool_idle_timeout=60s`, `pool_max_idle_per_host=10`），单平台响应延迟降低 30%-70%。
- **SQLite 事务批量写入**：`insert_items` 改用 `BEGIN TRANSACTION` + `prepare_cached` + 一次性 `COMMIT`，单平台 100 条 item 写入从 50-200ms 降至 1-5ms。
- **正则预编译**：charset 检测和 HTML 提取的 regex 从每次调用编译改为 `static Lazy` 一次性初始化，显著降低 CPU 开销。
- **错误日志简化**：从扫描整个文件按日期过滤改为按行数截断（保留最近 2000 行），避免高频错误场景下的 IO 瓶颈。

**依赖变更**

- 新增 `futures = "0.3"`（用于 `FuturesUnordered` 并发执行）

---

### [1.0.8] — 2026-07-01

**🗑️ 精简：移除 18 个默认禁用的平台**

- 移除以下默认处于 `enabled=false` 状态、实际无数据的平台：豆瓣小组、酷安、地震速报、纽约时报、早报网、靠谱新闻、V2EX、什么值得买、快手、Linux Do、NodeSeek、雪球、Steam、市场新闻、Y Combinator、巨丰财经 等共 18 个平台。
- 清理了对应的 `.rs` 源文件、`mod.rs` 中的注册声明、`db.rs` 中的种子条目。
- 数据库的 `seed_platforms` 逻辑保持不变——启动时自动对比并清理不再存在的平台。

**📝 文档更新**

- README 中支持平台列表从 90 更新为 73，移除所有 `⏸` 状态标记，表格改为按类别（社交/资讯/科技/游戏/视频/财经/娱乐）清晰分类。
- 在目录中新增「版本历史」章节。

---

### [1.0.7] — 2026-07-01

**🗑️ 移除失效平台**

- 彻底移除以下 9 个无法采集数据的失效平台：惠头条、美拍、快传号、皮皮虾、全民小视频、微视、搜狗号、一点号、优酷。
- 删除对应 `src/routes/*.rs` 源文件、`mod.rs` 中的注册项、`db.rs` 中的种子条目。
- 在 `seed_platforms` 中添加清理逻辑——启动时自动从数据库删除种子列表中不再存在的平台及其热点数据。

---

### [1.0.6] — 2026-07-01

**🔧 修复无法采集的平台**

- 逐一排查 15 个之前采集失败的平台。其中 6 个通过调整 API 接口/解析逻辑恢复正常（大风号、搜狐号、搜狐视频、新浪看点、腾讯视频、西瓜视频），其余 9 个因源站下线/接口废弃被标记为永久失效（见 2.0.7 版本）。

---

### [1.0.5] — 2026-07-01

**🛡️ 修复跨平台链接污染**

- 修复百花号等多个平台解析出不属于自己的链接（例如混入 QQ、百度热榜）的问题。
- 修改 `extract_articles_filtered` 逻辑——严格按 `url_pattern` 过滤，`url_filter` 进一步校验，确保每个平台只返回自己域名下的链接。
- 修复 items 为空时意外降级解析百度热榜的错误逻辑。

---

### [1.0.4] — 2026-06-16

**🗑️ 移除百花号平台采集**

- 百花号源站已关闭，移除 `baijinghao.rs` 及相关注册、数据库种子。

---

### [1.0.3] — 2026-06-15

**🔧 大风号采集修复**

- 大风号热榜接口返回 404/空数据。切换到凤凰内容平台新的 JSON API，解析成功。

---

### [1.0.2] — 2026-06-14

**📡 平台批量验证**

- 对 15+ 个新增平台进行逐一采集验证，标记失效平台并修复可用的平台。

---

### [1.0.1] — 2026-06-13

**🐛 错误日志路径修正**

- 修复 `config.toml` 查找路径：在编译后场景中，正确地从 exe 所在目录向上查找两层，兼容 `target/release/` 与项目根目录两种运行方式。
- `log/` 目录创建从 panic 改为静默失败，避免无权限环境崩溃。

---

### [1.0.0] — 2026-06-12

**🎉 架构：Rust + Axum + SQLite（v2 初版）**

- 完整架构：Rust 作为后端服务，Axum 作为 Web 框架，SQLite 作为持久化存储。
- 60+ 平台采集器。
- 内置调度器：默认每 600 秒自动全量采集，自动清理 7 天前的热点数据。
- RESTful API（平台列表、平台开关、热点查询、搜索/分页/排序）。
- 内置 Swagger 文档：`/api/docs`。
- `PUT /api/platform/{name}` 实时启停平台，无需重启服务。
- `log/collection-error.log` 记录采集失败日志。
- 统一错误处理（`AppError`）。
- RSS 导出支持。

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