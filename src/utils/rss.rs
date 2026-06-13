#[derive(Debug, Default)]
pub struct RssItem {
    pub title: Option<String>,
    pub link: Option<String>,
    pub guid: Option<String>,
    pub content: Option<String>,
    pub content_snippet: Option<String>,
    pub author: Option<String>,
    pub pub_date: Option<i64>,
    pub categories: Vec<String>,
}

pub async fn parse_rss(xml: &str) -> Result<Vec<RssItem>, String> {
    parse_rss_bytes(xml.as_bytes()).await
}

pub async fn parse_rss_bytes(xml: &[u8]) -> Result<Vec<RssItem>, String> {
    let feed = feed_rs::parser::parse(xml).map_err(|e| format!("RSS parse error: {}", e))?;
    let mut items = Vec::new();

    for entry in feed.entries {
        let pub_date = entry.published.map(|d| d.timestamp_millis()).or_else(|| {
            entry.updated.map(|d| d.timestamp_millis())
        });

        items.push(RssItem {
            title: entry.title.map(|t| t.content),
            link: entry.links.first().map(|l| l.href.clone()),
            guid: entry.id.into(),
            content: entry.content.and_then(|c| c.body),
            content_snippet: entry.summary.map(|s| s.content),
            author: entry.authors.first().map(|a| a.name.clone()),
            pub_date,
            categories: entry.categories.iter().map(|c| c.term.clone()).collect(),
        });
    }

    Ok(items)
}
