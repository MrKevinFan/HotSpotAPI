pub fn parse_chinese_number(s: &str) -> f64 {
    let units = [
        ("亿", 1e8),
        ("万", 1e4),
        ("千", 1e3),
        ("百", 1e2),
    ];

    for (unit, multiplier) in &units {
        if s.contains(unit) {
            let num_str = s.replace(unit, "");
            if let Ok(n) = num_str.parse::<f64>() {
                return n * multiplier;
            }
        }
    }

    s.parse::<f64>().unwrap_or(0.0)
}
