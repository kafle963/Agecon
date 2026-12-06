use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use url::Url;

/// Structured data parsed from a single public HTML page.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedPage {
    pub url: String,
    pub title: Option<String>,
    pub meta_description: Option<String>,
    pub headings: Vec<String>,
    pub text_excerpt: String,
    pub internal_links: Vec<String>,
    pub social_links: Vec<String>,
    pub json_ld_snippets: Vec<String>,
}

/// Parses raw HTML into clean, readable text, metadata, headings, and links.
pub fn parse_html(page_url: &Url, html_body: &str) -> ParsedPage {
    let document = Html::parse_document(html_body);

    let title = select_first_text(&document, "title");
    let meta_description = select_meta_content(&document, "description")
        .or_else(|| select_meta_property(&document, "og:description"));

    let headings = select_all_texts(&document, "h1, h2, h3", 25);
    let json_ld_snippets = select_all_texts(&document, "script[type='application/ld+json']", 5);

    let (internal_links, social_links) = extract_links(&document, page_url);
    let text_excerpt = extract_clean_text(&document, 4500);

    ParsedPage {
        url: page_url.to_string(),
        title,
        meta_description,
        headings,
        text_excerpt,
        internal_links,
        social_links,
        json_ld_snippets,
    }
}

fn select_first_text(doc: &Html, css: &str) -> Option<String> {
    let sel = Selector::parse(css).ok()?;
    let el = doc.select(&sel).next()?;
    let text = normalize_whitespace(&el.text().collect::<Vec<_>>().join(" "));
    if text.is_empty() { None } else { Some(text) }
}

fn select_meta_content(doc: &Html, name: &str) -> Option<String> {
    let sel = Selector::parse(&format!("meta[name='{name}']")).ok()?;
    let el = doc.select(&sel).next()?;
    el.value()
        .attr("content")
        .map(normalize_whitespace)
        .filter(|s| !s.is_empty())
}

fn select_meta_property(doc: &Html, prop: &str) -> Option<String> {
    let sel = Selector::parse(&format!("meta[property='{prop}']")).ok()?;
    let el = doc.select(&sel).next()?;
    el.value()
        .attr("content")
        .map(normalize_whitespace)
        .filter(|s| !s.is_empty())
}

fn select_all_texts(doc: &Html, css: &str, limit: usize) -> Vec<String> {
    let Ok(sel) = Selector::parse(css) else {
        return Vec::new();
    };
    doc.select(&sel)
        .filter_map(|el| {
            let text = normalize_whitespace(&el.text().collect::<Vec<_>>().join(" "));
            if text.is_empty() { None } else { Some(text) }
        })
        .take(limit)
        .collect()
}

fn extract_clean_text(doc: &Html, max_chars: usize) -> String {
    let Ok(body_sel) = Selector::parse("body") else {
        return String::new();
    };
    let Some(body) = doc.select(&body_sel).next() else {
        return String::new();
    };

    let mut chunks = Vec::new();
    for node in body.descendants() {
        if let Some(text_node) = node.value().as_text() {
            // Skip text inside script, style, noscript, or svg elements
            let is_ignored_parent = node.ancestors().any(|anc| {
                anc.value()
                    .as_element()
                    .is_some_and(|el| matches!(el.name(), "script" | "style" | "noscript" | "svg"))
            });
            if !is_ignored_parent {
                let cleaned = normalize_whitespace(text_node);
                if !cleaned.is_empty() {
                    chunks.push(cleaned);
                }
            }
        }
    }

    let joined = chunks.join(" ");
    joined.chars().take(max_chars).collect()
}

fn extract_links(doc: &Html, base_url: &Url) -> (Vec<String>, Vec<String>) {
    let Ok(sel) = Selector::parse("a[href]") else {
        return (Vec::new(), Vec::new());
    };

    let mut internal = Vec::new();
    let mut social = Vec::new();

    for el in doc.select(&sel) {
        let Some(href) = el.value().attr("href") else {
            continue;
        };
        let href = href.trim();
        if href.is_empty() || href.starts_with('#') || href.starts_with("mailto:") || href.starts_with("tel:") {
            continue;
        }
        let Ok(resolved) = base_url.join(href) else {
            continue;
        };
        if !matches!(resolved.scheme(), "http" | "https") {
            continue;
        }

        let host = resolved.host_str().unwrap_or_default().to_lowercase();
        if is_social_domain(&host) {
            let s = resolved.to_string();
            if !social.contains(&s) {
                social.push(s);
            }
        } else if resolved.host_str() == base_url.host_str() {
            let mut clean = resolved;
            clean.set_fragment(None);
            let s = clean.to_string();
            if !internal.contains(&s) {
                internal.push(s);
            }
        }
    }

    (internal, social)
}

fn is_social_domain(host: &str) -> bool {
    [
        "linkedin.com",
        "twitter.com",
        "x.com",
        "github.com",
        "instagram.com",
        "facebook.com",
        "youtube.com",
    ]
    .iter()
    .any(|d| host == *d || host.ends_with(&format!(".{d}")))
}

fn normalize_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_title_meta_headings_and_strips_scripts() {
        let html = r#"
            <html>
              <head>
                <title>Northwind Bakery</title>
                <meta name="description" content="Artisan sourdough in Portland." />
              </head>
              <body>
                <script>alert("ignore me")</script>
                <h1>Fresh Bread Daily</h1>
                <p>Open 7am to 4pm.</p>
                <a href="/services">Services</a>
                <a href="https://instagram.com/northwind">Instagram</a>
              </body>
            </html>
        "#;
        let url = Url::parse("https://northwind.example").unwrap();
        let parsed = parse_html(&url, html);

        assert_eq!(parsed.title.as_deref(), Some("Northwind Bakery"));
        assert_eq!(
            parsed.meta_description.as_deref(),
            Some("Artisan sourdough in Portland.")
        );
        assert_eq!(parsed.headings, vec!["Fresh Bread Daily"]);
        assert!(!parsed.text_excerpt.contains("alert"));
        assert!(parsed.text_excerpt.contains("Open 7am to 4pm."));
        assert_eq!(
            parsed.internal_links,
            vec!["https://northwind.example/services"]
        );
        assert_eq!(
            parsed.social_links,
            vec!["https://instagram.com/northwind"]
        );
    }
}
