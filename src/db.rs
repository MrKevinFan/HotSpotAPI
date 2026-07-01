use std::sync::Mutex;
use rusqlite::{Connection, params};
use serde_json::Value;
use crate::config::Config;
use crate::error::{AppError, AppResult};
use crate::models::{HotItem, Platform};

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// 初始化数据库，创建表结构，自动播种所有平台
    pub fn init() -> AppResult<Self> {
        let db_path = Config::resolve_path(&Config::current_database().path);
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }

        let conn = Connection::open(&db_path)?;

        // WAL 模式 + 性能调优 PRAGMA（写入提速 5-10x，并发读无阻塞）
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA temp_store = MEMORY;
             PRAGMA mmap_size = 268435456;
             PRAGMA cache_size = -2000;
             PRAGMA busy_timeout = 5000;"
        )?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS platforms (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL DEFAULT '',
                category TEXT NOT NULL DEFAULT 'other',
                link TEXT NOT NULL DEFAULT '',
                description TEXT,
                enabled INTEGER NOT NULL DEFAULT 1,
                subscribed INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS hot_items (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                platform TEXT NOT NULL,
                item_id TEXT NOT NULL,
                title TEXT NOT NULL,
                description TEXT,
                link TEXT,
                mobile_link TEXT,
                hot_score INTEGER,
                author TEXT,
                cover TEXT,
                extra TEXT,
                pub_date INTEGER,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                UNIQUE(platform, item_id)
            );
            CREATE INDEX IF NOT EXISTS idx_hot_items_platform ON hot_items(platform);
            CREATE INDEX IF NOT EXISTS idx_hot_items_created ON hot_items(created_at);
            CREATE INDEX IF NOT EXISTS idx_hot_items_pubdate ON hot_items(pub_date);"
        )?;

        // 迁移：对旧数据库添加 subscribed 字段（schema 变化后已存在则跳过）
        conn.execute_batch(
            "ALTER TABLE platforms ADD COLUMN subscribed INTEGER NOT NULL DEFAULT 0;"
        ).ok();

        let db = Self { conn: Mutex::new(conn) };
        db.seed_platforms()?;
        Ok(db)
    }

    // ===================== 平台管理 =====================

    fn seed_platforms(&self) -> AppResult<()> {
        let platforms = vec![
            ("weibo", "微博热搜", "social", "https://weibo.com", "微博热搜榜", true),
            ("wechat", "微信热搜榜", "social", "https://weread.qq.com", "微信读书热榜（微信生态）", true),
            ("zhihu", "知乎热榜", "social", "https://www.zhihu.com", "知乎热门内容", true),
            ("zhihu_daily", "知乎日报", "news", "https://daily.zhihu.com", "知乎每日精选", true),
            ("bilibili", "B站热门", "video", "https://www.bilibili.com", "哔哩哔哩热门视频", true),
            ("juejin", "掘金热榜", "tech", "https://juejin.cn", "掘金热门文章", true),
            ("douyin", "抖音热搜", "video", "https://www.douyin.com", "抖音热搜榜", true),
            ("toutiao", "今日头条", "news", "https://www.toutiao.com", "今日头条热榜", true),
            ("baidu", "百度热搜", "news", "https://www.baidu.com", "百度热搜榜", true),
            ("baijiahao", "百家号热榜", "news", "https://baijiahao.baidu.com", "百度百家号热榜", true),
            ("qiehao", "企鹅号热榜", "news", "https://kuaibao.qq.com", "腾讯企鹅号热榜", true),
            ("dayuhao", "大鱼号热榜", "news", "https://www.uc.cn", "阿里巴巴UC大鱼号热榜", true),
            ("wangyihao", "网易号热榜", "news", "https://dy.163.com", "网易号内容热榜", true),
            ("sohuhao", "搜狐号热榜", "news", "https://www.sohu.com", "搜狐号内容热榜", true),
            ("qqkandian", "QQ看点热榜", "news", "https://kandian.qq.com", "QQ看点内容热榜", true),
            ("dongfanghao", "东方号热榜", "news", "https://mini.eastday.com", "东方资讯东方号热榜", true),
            ("xinlangkandian", "新浪看点热榜", "news", "https://k.sina.com.cn", "新浪内容新浪看点热榜", true),
            ("dafenghao", "大风号热榜", "news", "https://feng.ifeng.com", "凤凰内容大风号热榜", true),
            ("miaopaihao", "秒拍号热榜", "video", "https://www.miaopai.com", "秒拍秒拍号热榜", true),
            ("tengxunshipin", "腾讯视频热榜", "video", "https://v.qq.com", "腾讯视频热门内容", true),
            ("sohushipin", "搜狐视频热榜", "video", "https://tv.sohu.com", "搜狐视频热门内容", true),
            ("xiguashipin", "西瓜视频热榜", "video", "https://www.ixigua.com", "字节西瓜视频热门内容", true),
            ("thepaper", "澎湃新闻", "news", "https://www.thepaper.cn", "澎湃新闻热榜", true),
            ("github", "GitHub 热门", "tech", "https://github.com", "GitHub 热门仓库", true),
            ("ithome", "IT之家", "tech", "https://www.ithome.com", "IT之家热榜", true),
            ("ithome_xijiayi", "IT之家喜加一", "tech", "https://www.ithome.com", "IT之家喜加一", true),
            ("tieba", "百度贴吧", "social", "https://tieba.baidu.com", "百度贴吧热议", true),
            ("csdn", "CSDN", "tech", "https://www.csdn.net", "CSDN 热门", true),
            ("acfun", "AcFun", "video", "https://www.acfun.cn", "AcFun 热门", true),
            ("ngabbs", "NGA", "game", "https://ngabbs.com", "NGA 热帖", true),
            ("hupu", "虎扑", "social", "https://www.hupu.com", "虎扑热门", true),
            ("huxiu", "虎嗅", "news", "https://www.huxiu.com", "虎嗅精选", true),
            ("sspai", "少数派", "tech", "https://sspai.com", "少数派热门", true),
            ("douban_movie", "豆瓣电影", "entertainment", "https://movie.douban.com", "豆瓣热门电影", true),
            ("dgtle", "数字尾巴", "tech", "https://www.dgtle.com", "数字尾巴热门", true),
            ("gameres", "游戏葡萄", "game", "https://youxiputao.com", "游戏葡萄热门", true),
            ("geekpark", "极客公园", "tech", "https://www.geekpark.net", "极客公园精选", true),
            ("genshin", "原神", "game", "https://ys.mihoyo.com", "原神相关", true),
            ("honkai", "崩坏3", "game", "https://www.bh3.com", "崩坏3相关", true),
            ("starrail", "崩坏星穹铁道", "game", "https://sr.mihoyo.com", "星穹铁道相关", true),
            ("miyoushe", "米游社", "game", "https://www.miyoushe.com", "米游社热门", true),
            ("guokr", "果壳", "news", "https://www.guokr.com", "果壳精选", true),
            ("hellogithub", "HelloGitHub", "tech", "https://hellogithub.com", "HelloGitHub 月刊", true),
            ("history", "历史今天", "news", "", "历史上的今天", true),
            ("ifanr", "爱范儿", "tech", "https://www.ifanr.com", "爱范儿精选", true),
            ("jianshu", "简书", "social", "https://www.jianshu.com", "简书热门", true),
            ("lol", "英雄联盟", "game", "https://lol.qq.com", "LOL 相关", true),
            ("newsmth", "水木社区", "social", "https://www.newsmth.net", "水木社区热帖", true),
            ("producthunt", "Product Hunt", "tech", "https://www.producthunt.com", "Product Hunt 今日", true),
            ("qq_news", "腾讯新闻", "news", "https://news.qq.com", "腾讯新闻热榜", true),
            ("sina", "新浪新闻", "news", "https://news.sina.com.cn", "新浪新闻热榜", true),
            ("sina_news", "新浪热点", "news", "https://news.sina.com.cn", "新浪热点", true),
            ("weatheralarm", "天气预警", "news", "", "气象灾害预警", true),
            ("weread", "微信读书", "social", "https://weread.qq.com", "微信读书热门", true),
            ("yystv", "游研社", "game", "https://www.yystv.cn", "游研社热门", true),
            ("fifty_one_cto", "51CTO", "tech", "https://www.51cto.com", "51CTO 热门", true),
            ("fifty_two_pojie", "52破解", "tech", "https://www.52pojie.cn", "52破解论坛热帖", true),
            ("freebuf", "FreeBuf", "tech", "https://www.freebuf.com", "FreeBuf 网络安全", true),
            ("wallstreetcn", "华尔街见闻", "finance", "https://wallstreetcn.com", "华尔街见闻实时资讯", true),
            ("wallstreetcn_news", "华尔街见闻资讯", "finance", "https://wallstreetcn.com", "华尔街见闻资讯", true),
            ("wallstreetcn_hot", "华尔街见闻热门", "finance", "https://wallstreetcn.com", "华尔街见闻热门文章", true),
            ("douban", "豆瓣热门电影", "entertainment", "https://movie.douban.com", "豆瓣热门电影 API", true),
            ("cankaoxiaoxi", "参考消息", "news", "http://www.cankaoxiaoxi.com", "参考消息", true),
            ("aihot", "AI 热点", "tech", "https://aihot.virxact.com", "AI 领域热点", true),
            ("ghxi", "果核剥壳", "tech", "https://www.ghxi.com", "果核剥壳软件分享", true),
            ("ifeng", "凤凰网", "news", "https://www.ifeng.com", "凤凰网资讯", true),
            ("iqiyi", "爱奇艺", "video", "https://www.iqiyi.com", "爱奇艺热播榜", true),
            ("jin10", "金十数据", "finance", "https://www.jin10.com", "金十数据快讯", true),
            ("tencent", "腾讯新闻综合", "news", "https://news.qq.com", "腾讯新闻综合", true),
            ("nowcoder", "牛客网", "tech", "https://www.nowcoder.com", "牛客网热门", true),
            ("qqvideo", "腾讯视频", "video", "https://v.qq.com", "腾讯视频热搜榜", true),
            ("solidot", "Solidot", "tech", "https://www.solidot.org", "Solidot 科技新闻", true),
            ("36kr", "36氪", "tech", "https://36kr.com", "36氪热门榜单", true),
        ];

        for (name, title, category, link, desc, enabled) in &platforms {
            self.conn.lock().unwrap().execute(
                "INSERT INTO platforms (name, title, category, link, description, enabled)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(name) DO UPDATE SET title=excluded.title, category=excluded.category,
                     link=excluded.link, description=excluded.description, enabled=excluded.enabled",
                params![name, title, category, link, desc, if *enabled { 1i32 } else { 0i32 }],
            ).ok();
        }

        // 删除种子列表中不再存在的失效平台（及其对应的热点数据）
        let valid_names: Vec<&str> = platforms.iter().map(|(n, _, _, _, _, _)| *n).collect();
        let placeholders = (0..valid_names.len())
            .map(|i| format!("?{}", i + 1))
            .collect::<Vec<_>>()
            .join(",");
        let guard = self.conn.lock().unwrap();

        // 清理热点数据
        let delete_items_sql = format!(
            "DELETE FROM hot_items WHERE platform NOT IN ({})",
            placeholders
        );
        let mut params_vec: Vec<&dyn rusqlite::ToSql> = Vec::new();
        for n in &valid_names { params_vec.push(n); }
        guard.execute(&delete_items_sql, params_vec.as_slice()).ok();

        // 清理平台记录
        let delete_platforms_sql = format!(
            "DELETE FROM platforms WHERE name NOT IN ({})",
            placeholders
        );
        let mut params_vec2: Vec<&dyn rusqlite::ToSql> = Vec::new();
        for n in &valid_names { params_vec2.push(n); }
        guard.execute(&delete_platforms_sql, params_vec2.as_slice()).ok();

        Ok(())
    }

    pub fn get_subscribed_platforms(&self) -> AppResult<Vec<Platform>> {
        let guard = self.conn.lock().unwrap();
        let mut stmt = guard.prepare(
            "SELECT id, name, title, category, link, description, enabled, subscribed
             FROM platforms WHERE enabled = 1 AND subscribed = 1 ORDER BY name"
        )?;
        let items = stmt.query_map([], |row| {
            Ok(Platform {
                id: row.get(0)?,
                name: row.get(1)?,
                title: row.get(2)?,
                category: row.get(3)?,
                link: row.get(4)?,
                description: row.get(5)?,
                enabled: row.get::<_, i32>(6)? != 0,
                subscribed: row.get::<_, i32>(7)? != 0,
            })
        })?.filter_map(|r| r.ok()).collect();
        Ok(items)
    }

    pub fn get_all_platforms(&self) -> AppResult<Vec<Platform>> {
        let guard = self.conn.lock().unwrap();
        let mut stmt = guard.prepare(
            "SELECT id, name, title, category, link, description, enabled, subscribed
             FROM platforms ORDER BY name"
        )?;
        let items = stmt.query_map([], |row| {
            Ok(Platform {
                id: row.get(0)?,
                name: row.get(1)?,
                title: row.get(2)?,
                category: row.get(3)?,
                link: row.get(4)?,
                description: row.get(5)?,
                enabled: row.get::<_, i32>(6)? != 0,
                subscribed: row.get::<_, i32>(7)? != 0,
            })
        })?.filter_map(|r| r.ok()).collect();
        Ok(items)
    }

    pub fn get_platform(&self, name: &str) -> AppResult<Option<Platform>> {
        let guard = self.conn.lock().unwrap();
        let mut stmt = guard.prepare(
            "SELECT id, name, title, category, link, description, enabled, subscribed
             FROM platforms WHERE name = ?1"
        )?;
        let mut rows = stmt.query_map(params![name], |row| {
            Ok(Platform {
                id: row.get(0)?,
                name: row.get(1)?,
                title: row.get(2)?,
                category: row.get(3)?,
                link: row.get(4)?,
                description: row.get(5)?,
                enabled: row.get::<_, i32>(6)? != 0,
                subscribed: row.get::<_, i32>(7)? != 0,
            })
        })?;
        match rows.next() {
            Some(Ok(p)) => Ok(Some(p)),
            _ => Ok(None),
        }
    }

    pub fn update_platform(&self, name: &str, title: Option<&str>, category: Option<&str>, link: Option<&str>, description: Option<&str>, enabled: Option<bool>) -> AppResult<bool> {
        let guard = self.conn.lock().unwrap();
        let current = self.get_platform(name)?;
        let p = current.ok_or_else(|| AppError::NotFound(format!("Platform not found: {}", name)))?;

        guard.execute(
            "UPDATE platforms SET title = ?1, category = ?2, link = ?3, description = ?4, enabled = ?5 WHERE name = ?6",
            params![
                title.unwrap_or(&p.title),
                category.unwrap_or(&p.category),
                link.unwrap_or(&p.link),
                description.or(p.description.as_deref()),
                enabled.map(|e| if e { 1i32 } else { 0i32 }).unwrap_or(if p.enabled { 1 } else { 0 }),
                name,
            ],
        )?;
        Ok(true)
    }

    pub fn set_subscribed(&self, name: &str, subscribed: bool) -> AppResult<bool> {
        let guard = self.conn.lock().unwrap();
        let n = guard.execute(
            "UPDATE platforms SET subscribed = ?1 WHERE name = ?2",
            params![if subscribed { 1i32 } else { 0i32 }, name],
        )?;
        if n == 0 {
            return Err(AppError::NotFound(format!("Platform not found: {}", name)));
        }
        Ok(true)
    }

    pub fn batch_set_subscribed(&self, names: &[String], subscribed: bool) -> AppResult<usize> {
        let guard = self.conn.lock().unwrap();
        let mut count = 0usize;
        for name in names {
            if guard.execute(
                "UPDATE platforms SET subscribed = ?1 WHERE name = ?2",
                params![if subscribed { 1i32 } else { 0i32 }, name.as_str()],
            ).is_ok_and(|n| n > 0) {
                count += 1;
            }
        }
        Ok(count)
    }

    // ===================== 热点话题管理 =====================

    pub fn insert_items(&self, platform: &str, items: &[Value], limit: usize) -> AppResult<usize> {
        let guard = self.conn.lock().unwrap();
        let tx = guard.unchecked_transaction()?;
        let mut count = 0;
        let mut stmt = tx.prepare_cached(
            "INSERT OR IGNORE INTO hot_items (platform, item_id, title, description, link, mobile_link, hot_score, author, cover, extra, pub_date)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        )?;

        for item in items.iter().take(limit) {
            let item_id = match &item["id"] {
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                _ => continue,
            };

            let title = item["title"].as_str().unwrap_or("").to_string();
            let description = item["desc"].as_str().or_else(|| item["description"].as_str()).map(|s| s.to_string());
            let link = item["url"].as_str().map(|s| s.to_string());
            let mobile_link = item["mobileUrl"].as_str().map(|s| s.to_string());
            let hot_score = item["hot"].as_i64().or_else(|| item["hot"].as_str().and_then(|s| s.parse::<i64>().ok()));
            let author = item["author"].as_str().map(|s| s.to_string());
            let cover = item["cover"].as_str().map(|s| s.to_string());
            let extra = if let Some(obj) = item.as_object() {
                let extra_fields: serde_json::Map<String, Value> = obj.iter()
                    .filter(|(k, _)| !["id", "title", "desc", "description", "url", "mobileUrl", "hot", "author", "cover", "timestamp", "pubDate"].contains(&k.as_str()))
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                if extra_fields.is_empty() { None } else { Some(Value::Object(extra_fields)) }
            } else { None };
            let pub_date = item["timestamp"].as_i64().or_else(|| item["pubDate"].as_i64());

            let extra_str = extra.map(|v| v.to_string());
            if let Ok(n) = stmt.execute(params![platform, item_id, title, description, link, mobile_link, hot_score, author, cover, extra_str, pub_date]) {
                if n > 0 { count += 1; }
            }
        }
        drop(stmt);
        tx.commit()?;
        Ok(count)
    }

    pub fn get_platform_items(&self, platform: &str, limit: usize) -> AppResult<Vec<HotItem>> {
        let guard = self.conn.lock().unwrap();
        let mut stmt = guard.prepare(
            "SELECT id, platform, item_id, title, description, link, mobile_link,
                    hot_score, author, cover, extra, pub_date, created_at
             FROM hot_items WHERE platform = ?1
             ORDER BY pub_date DESC, id DESC LIMIT ?2"
        )?;
        let items = stmt.query_map(params![platform, limit], |row| {
            Ok(HotItem {
                id: row.get(0)?,
                platform: row.get(1)?,
                item_id: row.get(2)?,
                title: row.get(3)?,
                description: row.get(4)?,
                link: row.get(5)?,
                mobile_link: row.get(6)?,
                hot_score: row.get(7)?,
                author: row.get(8)?,
                cover: row.get(9)?,
                extra: row.get::<_, Option<String>>(10)?.and_then(|s| serde_json::from_str(&s).ok()),
                pub_date: row.get(11)?,
                created_at: row.get(12)?,
            })
        })?.filter_map(|r| r.ok()).collect();
        Ok(items)
    }

    /// 查询热点话题，支持平台筛选、关键词搜索、排序
    pub fn query_topics(&self, platform: Option<&str>, keyword: Option<&str>, sort_by: Option<&str>, sort_order: Option<&str>, limit: usize, offset: usize) -> AppResult<Vec<HotItem>> {
        let guard = self.conn.lock().unwrap();
        let mut sql = "SELECT id, platform, item_id, title, description, link, mobile_link,
                       hot_score, author, cover, extra, pub_date, created_at
                       FROM hot_items WHERE 1=1".to_string();
        let mut p: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

        if let Some(pl) = platform {
            sql.push_str(" AND platform = ?");
            p.push(Box::new(pl.to_string()));
        }
        if let Some(kw) = keyword {
            sql.push_str(" AND (title LIKE ? OR description LIKE ?)");
            let like = format!("%{}%", kw);
            p.push(Box::new(like.clone()));
            p.push(Box::new(like));
        }
        // 动态排序
        let order_col = match sort_by {
            Some("hot") | Some("hot_score") => "hot_score",
            Some("created") | Some("created_at") => "created_at",
            Some("pub_date") => "pub_date",
            _ => "pub_date",
        };
        let order_dir = match sort_order {
            Some("asc") | Some("ASC") => "ASC",
            _ => "DESC",
        };
        let order_sql = format!(" ORDER BY {} {}, id DESC LIMIT ? OFFSET ?", order_col, order_dir);
        sql.push_str(&order_sql);
        p.push(Box::new(limit as i64));
        p.push(Box::new(offset as i64));

        let params_refs: Vec<&dyn rusqlite::types::ToSql> = p.iter().map(|b| b.as_ref()).collect();
        let mut stmt = guard.prepare(&sql)?;
        let items = stmt.query_map(params_refs.as_slice(), |row| {
            Ok(HotItem {
                id: row.get(0)?,
                platform: row.get(1)?,
                item_id: row.get(2)?,
                title: row.get(3)?,
                description: row.get(4)?,
                link: row.get(5)?,
                mobile_link: row.get(6)?,
                hot_score: row.get(7)?,
                author: row.get(8)?,
                cover: row.get(9)?,
                extra: row.get::<_, Option<String>>(10)?.and_then(|s| serde_json::from_str(&s).ok()),
                pub_date: row.get(11)?,
                created_at: row.get(12)?,
            })
        })?.filter_map(|r| r.ok()).collect();
        Ok(items)
    }

    pub fn get_topic_by_id(&self, id: i64) -> AppResult<Option<HotItem>> {
        let guard = self.conn.lock().unwrap();
        let mut stmt = guard.prepare(
            "SELECT id, platform, item_id, title, description, link, mobile_link,
                    hot_score, author, cover, extra, pub_date, created_at
             FROM hot_items WHERE id = ?1"
        )?;
        let mut rows = stmt.query_map(params![id], |row| {
            Ok(HotItem {
                id: row.get(0)?,
                platform: row.get(1)?,
                item_id: row.get(2)?,
                title: row.get(3)?,
                description: row.get(4)?,
                link: row.get(5)?,
                mobile_link: row.get(6)?,
                hot_score: row.get(7)?,
                author: row.get(8)?,
                cover: row.get(9)?,
                extra: row.get::<_, Option<String>>(10)?.and_then(|s| serde_json::from_str(&s).ok()),
                pub_date: row.get(11)?,
                created_at: row.get(12)?,
            })
        })?;
        match rows.next() {
            Some(Ok(item)) => Ok(Some(item)),
            _ => Ok(None),
        }
    }

    pub fn delete_topic(&self, id: i64) -> AppResult<bool> {
        let n = self.conn.lock().unwrap().execute("DELETE FROM hot_items WHERE id = ?1", params![id])?;
        Ok(n > 0)
    }

    /// 导出所有话题
    pub fn export_topics(&self, platform: Option<&str>) -> AppResult<Vec<HotItem>> {
        let guard = self.conn.lock().unwrap();
        let (sql, p) = if let Some(pl) = platform {
            ("SELECT id, platform, item_id, title, description, link, mobile_link,
                    hot_score, author, cover, extra, pub_date, created_at
             FROM hot_items WHERE platform = ?1
             ORDER BY pub_date DESC, id DESC", vec![Box::new(pl.to_string()) as Box<dyn rusqlite::types::ToSql>])
        } else {
            ("SELECT id, platform, item_id, title, description, link, mobile_link,
                    hot_score, author, cover, extra, pub_date, created_at
             FROM hot_items ORDER BY pub_date DESC, id DESC", vec![])
        };
        let params_refs: Vec<&dyn rusqlite::types::ToSql> = p.iter().map(|b| b.as_ref()).collect();
        let mut stmt = guard.prepare(sql)?;
        let items = stmt.query_map(params_refs.as_slice(), |row| {
            Ok(HotItem {
                id: row.get(0)?,
                platform: row.get(1)?,
                item_id: row.get(2)?,
                title: row.get(3)?,
                description: row.get(4)?,
                link: row.get(5)?,
                mobile_link: row.get(6)?,
                hot_score: row.get(7)?,
                author: row.get(8)?,
                cover: row.get(9)?,
                extra: row.get::<_, Option<String>>(10)?.and_then(|s| serde_json::from_str(&s).ok()),
                pub_date: row.get(11)?,
                created_at: row.get(12)?,
            })
        })?.filter_map(|r| r.ok()).collect();
        Ok(items)
    }

    pub fn cleanup_old_data(&self) -> AppResult<usize> {
        let days = Config::current_database().retention_days;
        let deleted = self.conn.lock().unwrap().execute(
            "DELETE FROM hot_items WHERE created_at < datetime('now', ?1)",
            params![format!("-{} days", days)],
        )?;
        self.conn.lock().unwrap().execute("VACUUM", [])?;
        Ok(deleted)
    }

    pub fn get_update_time(&self, platform: &str) -> Option<String> {
        self.conn.lock().unwrap().query_row(
            "SELECT MAX(created_at) FROM hot_items WHERE platform = ?1",
            params![platform],
            |row| row.get(0),
        ).ok()
    }

    pub fn count_topics(&self, platform: Option<&str>) -> AppResult<usize> {
        let guard = self.conn.lock().unwrap();
        let (sql, p): (&str, Vec<Box<dyn rusqlite::types::ToSql>>) = if let Some(pl) = platform {
            ("SELECT COUNT(*) FROM hot_items WHERE platform = ?1", vec![Box::new(pl.to_string())])
        } else {
            ("SELECT COUNT(*) FROM hot_items", vec![])
        };
        let params_refs: Vec<&dyn rusqlite::types::ToSql> = p.iter().map(|b| b.as_ref()).collect();
        let count: usize = guard.query_row(sql, params_refs.as_slice(), |row| row.get(0))?;
        Ok(count)
    }
}