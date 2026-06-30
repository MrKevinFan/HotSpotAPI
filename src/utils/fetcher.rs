use std::collections::HashMap;
use std::collections::HashSet;
use crate::error::AppResult;
use serde_json::Value;
use regex::Regex;

fn build_client() -> reqwest::Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
}

/// 检测编码并将字节转换为UTF-8字符串
fn bytes_to_utf8(bytes: &[u8], content_type: &str) -> String {
    // 1. 先从Content-Type header中查找
    let header_charset = Regex::new(r#"charset=["']?([\w-]+)"#)
        .ok()
        .and_then(|re| re.captures(content_type))
        .and_then(|cap| cap.get(1).map(|m| m.as_str().to_lowercase()));

    let charset = header_charset.or_else(|| {
        // 2. 从HTML meta标签中查找
        let html_head = String::from_utf8_lossy(&bytes[..bytes.len().min(2000)]);
        let meta_re = Regex::new(r#"charset=["']?([\w-]+)"#).ok()?;
        meta_re.captures(&html_head)
            .and_then(|cap| cap.get(1).map(|m| m.as_str().to_lowercase()))
    });

    match charset.as_deref() {
        Some("gbk") | Some("gb2312") | Some("gb18030") => {
            encoding_rs::GBK.decode(bytes).0.into_owned()
        }
        Some("big5") | Some("big5-hkscs") => {
            encoding_rs::BIG5.decode(bytes).0.into_owned()
        }
        Some("iso-8859-1") | Some("latin-1") | Some("latin1") => {
            encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned()
        }
        Some("euc-jp") => {
            encoding_rs::EUC_JP.decode(bytes).0.into_owned()
        }
        Some("shift_jis") | Some("shift-jis") | Some("sjis") => {
            encoding_rs::SHIFT_JIS.decode(bytes).0.into_owned()
        }
        Some("euc-kr") => {
            encoding_rs::EUC_KR.decode(bytes).0.into_owned()
        }
        // 默认用UTF-8
        _ => {
            String::from_utf8_lossy(bytes).into_owned()
        }
    }
}

pub async fn get_value(url: &str, headers: Option<HashMap<String, String>>, params: Option<Vec<(String, String)>>) -> AppResult<Value> {
    let client = build_client()?;
    let mut req = client.get(url).header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36");
    if let Some(h) = headers { for (k, v) in h { req = req.header(&k, &v); } }
    if let Some(p) = params { req = req.query(&p); }
    let resp = req.send().await?;
    let content_type = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    if content_type.contains("json") {
        Ok(resp.json().await?)
    } else {
        let bytes = resp.bytes().await?;
        Ok(Value::String(bytes_to_utf8(&bytes, &content_type)))
    }
}

pub async fn get_text(url: &str, headers: Option<HashMap<String, String>>) -> AppResult<String> {
    let client = build_client()?;
    let mut req = client.get(url).header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36");
    if let Some(h) = headers { for (k, v) in h { req = req.header(&k, &v); } }
    let resp = req.send().await?;
    let content_type = resp.headers().get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let bytes = resp.bytes().await?;
    Ok(bytes_to_utf8(&bytes, &content_type))
}

pub async fn get_bytes(url: &str, headers: Option<HashMap<String, String>>) -> AppResult<Vec<u8>> {
    let client = build_client()?;
    let mut req = client.get(url).header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36");
    if let Some(h) = headers { for (k, v) in h { req = req.header(&k, &v); } }
    Ok(req.send().await?.bytes().await?.to_vec())
}

pub async fn post_value(url: &str, headers: Option<HashMap<String, String>>, body: Option<Value>) -> AppResult<Value> {
    let client = build_client()?;
    let mut req = client.post(url).header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36");
    if let Some(h) = headers { for (k, v) in h { req = req.header(&k, &v); } }
    if let Some(b) = body { req = req.json(&b); }
    Ok(req.send().await?.json().await?)
}

/// 从HTML中解析文章链接和标题
/// url_pattern: 要匹配的URL片段（如 "ifeng.com/c/" 或 "sohu.com/a/"）
/// url_filter: URL内容必须包含的额外模式（如 "/doc-" 或 ".shtml"）
/// prefix: 相对URL的补全前缀（如 "https://www.ifeng.com"）
/// 返回 Vec<(title, url)>
pub fn extract_articles_filtered(html: &str, url_pattern: &str, url_filter: &str, prefix: &str, max: usize) -> Vec<(String, String)> {
    let mut results: Vec<(String, String)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    let href_patterns: [(usize, usize, &str); 4] = [
        (1, 2, r#"<a[^>]+href=["']([^"']*[^"'\s])["'][^>]*>([^<\n][^<\n]{3,100})</a>"#),
        (2, 1, r#"<a[^>]*>([^<\n][^<\n]{3,100})</a>[^<]*<[^>]+href=["']([^"']*[^"'\s])["']"#),
        (2, 1, r#"<a[^>]*title=["']([^"']{3,100})["'][^>]*href=["']([^"']*[^"'\s])["']"#),
        (1, 2, r#"<a[^>]+href=["']([^"']*[^"'\s])["'][^>]*title=["']([^"']{3,100})["']"#),
    ];

    let is_bad_title = |t: &str| -> bool {
        if t.len() < 3 || t.len() > 120 { return true; }
        let bad = ["登录", "注册", "首页", "APP", "客户端", "广告", "下载",
                    "频道", "导航", "更多", "全部", "点击", "查看", "协议",
                    "隐私", "政策", "版权", "联系", "关于我们", "加入我们",
                    "管理规则", "投诉流程", "个人信息", "用户协议",
                    "帐号与安全", "隐私政策", "社区管理", "论坛热榜", "论坛导读"];
        bad.iter().any(|b| t.contains(b))
    };

    for (url_idx, title_idx, pat) in href_patterns.iter() {
        let re = match regex::Regex::new(pat) {
            Ok(r) => r, Err(_) => continue,
        };
        for cap in re.captures_iter(html) {
            if results.len() >= max { break; }

            let url_raw = cap.get(*url_idx).map(|m| m.as_str().to_string()).unwrap_or_default();
            let title_raw = cap.get(*title_idx).map(|m| m.as_str().trim().to_string()).unwrap_or_default();

            let title = title_raw
                .replace("&amp;", "&")
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"");

            if is_bad_title(&title) { continue; }

            let full_url = if url_raw.starts_with("http://") || url_raw.starts_with("https://") {
                url_raw
            } else if url_raw.starts_with("//") {
                format!("https:{}", url_raw)
            } else if url_raw.starts_with('/') {
                format!("{}{}", prefix, url_raw)
            } else {
                continue;
            };

            if !url_pattern.is_empty() && !full_url.contains(url_pattern) {
                continue;
            }

            if !url_filter.is_empty() && !full_url.contains(url_filter) {
                continue;
            }

            if !seen.insert(full_url.clone()) { continue; }
            results.push((title, full_url));
        }
        if results.len() >= max { break; }
    }

    results
}

pub fn extract_articles(html: &str, url_pattern: &str, prefix: &str, max: usize) -> Vec<(String, String)> {
    extract_articles_filtered(html, url_pattern, "", prefix, max)
}

/// 从JSON中深度查找list数组
pub fn find_json_list<'a>(value: &'a Value, max_depth: usize) -> Option<&'a Vec<Value>> {
    fn inner<'a>(value: &'a Value, depth: usize, max: usize) -> Option<&'a Vec<Value>> {
        if depth > max { return None; }
        match value {
            Value::Array(arr) => {
                if !arr.is_empty() && arr[0].is_object() {
                    return Some(arr);
                }
                for v in arr {
                    if let Some(r) = inner(v, depth + 1, max) { return Some(r); }
                }
                None
            }
            Value::Object(obj) => {
                for (_, v) in obj {
                    if let Some(r) = inner(v, depth + 1, max) { return Some(r); }
                }
                None
            }
            _ => None,
        }
    }
    inner(value, 0, max_depth)
}