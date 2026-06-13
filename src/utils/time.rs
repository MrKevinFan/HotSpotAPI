use chrono::{Local, NaiveDateTime, Datelike};

pub fn get_time(time_input: &str) -> Option<i64> {
    if let Ok(num) = time_input.parse::<i64>() {
        if num > 946684800000 {
            return Some(num);
        } else {
            return Some(num * 1000);
        }
    }

    let now = Local::now();

    if let Some(ts) = parse_relative_time(time_input, &now) {
        return Some(ts);
    }

    let formats = [
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%Y-%m-%d %H",
        "%Y-%m-%d",
        "%Y/%m/%d %H:%M:%S",
        "%Y/%m/%d",
    ];

    for fmt in &formats {
        if let Ok(dt) = NaiveDateTime::parse_from_str(time_input, fmt) {
            return Some(dt.and_utc().timestamp_millis());
        }
        if let Ok(d) = chrono::NaiveDate::parse_from_str(time_input, fmt) {
            let dt = d.and_hms_opt(0, 0, 0).unwrap();
            return Some(dt.and_utc().timestamp_millis());
        }
    }

    None
}

fn parse_relative_time(input: &str, now: &chrono::DateTime<Local>) -> Option<i64> {
    let input = input.trim();

    if let Some(hours) = input.strip_suffix("小时前") {
        if let Ok(n) = hours.trim().parse::<i64>() {
            return Some((*now - chrono::Duration::hours(n)).timestamp_millis());
        }
    }
    if let Some(mins) = input.strip_suffix("分钟前") {
        if let Ok(n) = mins.trim().parse::<i64>() {
            return Some((*now - chrono::Duration::minutes(n)).timestamp_millis());
        }
    }

    if input.starts_with("今天") {
        let time_str = input.replace("今天", "").trim().to_string();
        if let Some((h, m)) = parse_hhmm(&time_str) {
            return Some(
                now.date_naive()
                    .and_hms_opt(h as u32, m as u32, 0)
                    .unwrap()
                    .and_utc()
                    .timestamp_millis(),
            );
        }
    }

    if input.starts_with("昨天") || input.starts_with("昨日") {
        let time_str = input
            .replace("昨天", "")
            .replace("昨日", "")
            .trim()
            .to_string();
        if let Some((h, m)) = parse_hhmm(&time_str) {
            let yesterday = *now - chrono::Duration::days(1);
            return Some(
                yesterday
                    .date_naive()
                    .and_hms_opt(h as u32, m as u32, 0)
                    .unwrap()
                    .and_utc()
                    .timestamp_millis(),
            );
        }
    }

    if let Some(captures) = regex_lazy(input, r"^(\d{1,2})月(\d{1,2})日\s+(\d{2}):(\d{2})$") {
        if let (Ok(m), Ok(d), Ok(h), Ok(mi)) = (
            captures[1].parse::<u32>(),
            captures[2].parse::<u32>(),
            captures[3].parse::<u32>(),
            captures[4].parse::<u32>(),
        ) {
            let dt = now
                .date_naive()
                .with_month(m)?
                .with_day(d)?
                .and_hms_opt(h, mi, 0)
                .unwrap();
            return Some(dt.and_utc().timestamp_millis());
        }
    }

    if let Some(captures) = regex_lazy(input, r"^(\d{1,2})月(\d{1,2})日$") {
        if let (Ok(m), Ok(d)) = (captures[1].parse::<u32>(), captures[2].parse::<u32>()) {
            let dt = now
                .date_naive()
                .with_month(m)?
                .with_day(d)?
                .and_hms_opt(0, 0, 0)
                .unwrap();
            return Some(dt.and_utc().timestamp_millis());
        }
    }

    if let Some(captures) = regex_lazy(input, r"^(\d{2}):(\d{2})$") {
        if let (Ok(h), Ok(m)) = (captures[1].parse::<u32>(), captures[2].parse::<u32>()) {
            return Some(
                now.date_naive()
                    .and_hms_opt(h, m, 0)
                    .unwrap()
                    .and_utc()
                    .timestamp_millis(),
            );
        }
    }

    None
}

fn parse_hhmm(s: &str) -> Option<(i64, i64)> {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() == 2 {
        let h = parts[0].parse().ok()?;
        let m = parts[1].parse().ok()?;
        Some((h, m))
    } else {
        None
    }
}

fn regex_lazy<'t>(text: &'t str, pattern: &str) -> Option<regex::Captures<'t>> {
    use once_cell::sync::Lazy;
    use regex::Regex;
    static RE_CACHE: Lazy<std::sync::Mutex<std::collections::HashMap<String, Regex>>> =
        Lazy::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));

    let map = RE_CACHE.lock().unwrap();
    if let Some(re) = map.get(pattern) {
        return re.captures(text);
    }
    drop(map);
    let mut map = RE_CACHE.lock().unwrap();
    let re = map.entry(pattern.to_string()).or_insert_with(|| Regex::new(pattern).unwrap());
    re.captures(text)
}
