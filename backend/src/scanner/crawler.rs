use reqwest::{redirect::Policy, Client};
use std::{collections::HashSet, time::Duration};
use url::Url;

use crate::{
    config::AppConfig,
    errors::AppError,
    extractor::html_parser::{parse_html, ParsedPage},
    scanner::url_validator::validate_and_resolve_url,
};

const MAX_RESPONSE_BYTES: usize = 1_500_000;
const MAX_REDIRECTS: usize = 3;

/// Priority keywords for discovering relevant public business pages.
const RELEVANT_KEYWORDS: &[&str] = &[
    "about",
    "service",
    "services",
    "pricing",
    "price",
    "contact",
    "portfolio",
    "work",
    "faq",
    "hours",
];

/// Crawls a public website starting at `start_url`, respecting `robots.txt`,
/// using `sitemap.xml` when available, and staying within `config.scan_max_pages`.
pub async fn crawl_website(
    start_url: &Url,
    config: &AppConfig,
) -> Result<Vec<ParsedPage>, AppError> {
    // Disable automatic redirects so every redirect hop can be SSRF-validated.
    let client = Client::builder()
        .timeout(Duration::from_secs(config.scan_timeout_seconds))
        .redirect(Policy::none())
        .user_agent("AgeconBot/0.1 (+https://Agecon.dev)")
        .build()
        .map_err(|e| AppError::Internal(e.into()))?;

    let origin = format!(
        "{}://{}",
        start_url.scheme(),
        start_url.host_str().unwrap_or_default()
    );

    let disallowed_paths = fetch_robots_disallow(&client, &origin).await;
    let sitemap_urls = fetch_sitemap_urls(&client, &origin).await;

    let mut visited: HashSet<String> = HashSet::new();
    let mut pages: Vec<ParsedPage> = Vec::new();

    // 1. Always fetch the submitted homepage/start URL first.
    let start_str = start_url.to_string();
    if !is_disallowed(start_url.path(), &disallowed_paths) {
        if let Some(html) = safe_fetch_html(&client, start_url).await? {
            let parsed = parse_html(start_url, &html);
            visited.insert(start_str);
            pages.push(parsed);
        }
    }

    if pages.is_empty() {
        return Err(AppError::FetchError(
            "Could not retrieve readable HTML from the submitted URL".to_string(),
        ));
    }

    // 2. Collect candidate links from homepage + sitemap, prioritizing relevant business pages.
    let mut candidates: Vec<String> = Vec::new();
    for link in &pages[0].internal_links {
        if !candidates.contains(link) {
            candidates.push(link.clone());
        }
    }
    for link in sitemap_urls {
        if !candidates.contains(&link) {
            candidates.push(link);
        }
    }

    candidates.sort_by_key(|u| std::cmp::Reverse(score_url_relevance(u)));

    for candidate in candidates {
        if pages.len() >= config.scan_max_pages {
            break;
        }
        if visited.contains(&candidate) {
            continue;
        }
        let Ok(parsed_candidate) = validate_and_resolve_url(&candidate).await else {
            continue;
        };
        if parsed_candidate.host_str() != start_url.host_str() {
            continue;
        }
        if is_disallowed(parsed_candidate.path(), &disallowed_paths) {
            continue;
        }

        visited.insert(candidate);
        if let Ok(Some(html)) = safe_fetch_html(&client, &parsed_candidate).await {
            pages.push(parse_html(&parsed_candidate, &html));
        }
    }

    Ok(pages)
}

/// Fetches a URL while validating every redirect target against SSRF rules.
async fn safe_fetch_html(client: &Client, initial_url: &Url) -> Result<Option<String>, AppError> {
    let mut current_url = initial_url.clone();

    for _ in 0..=MAX_REDIRECTS {
        let resp = client
            .get(current_url.clone())
            .send()
            .await
            .map_err(|e| AppError::FetchError(format!("Request to {current_url} failed: {e}")))?;

        if resp.status().is_redirection() {
            let Some(loc) = resp.headers().get(reqwest::header::LOCATION) else {
                return Ok(None);
            };
            let loc_str = loc
                .to_str()
                .map_err(|_| AppError::FetchError("Invalid redirect location header".to_string()))?;
            let next_url = current_url
                .join(loc_str)
                .map_err(|e| AppError::FetchError(format!("Invalid redirect URL: {e}")))?;
            // Re-validate redirect target to prevent SSRF via open redirects!
            current_url = validate_and_resolve_url(next_url.as_str()).await?;
            continue;
        }

        if !resp.status().is_success() {
            return Ok(None);
        }

        let content_type = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_lowercase();

        if !content_type.contains("text/html") && !content_type.contains("application/xhtml+xml") {
            return Ok(None);
        }

        let bytes = resp
            .bytes()
            .await
            .map_err(|e| AppError::FetchError(format!("Failed reading body: {e}")))?;

        let slice = if bytes.len() > MAX_RESPONSE_BYTES {
            &bytes[..MAX_RESPONSE_BYTES]
        } else {
            &bytes[..]
        };

        return Ok(Some(String::from_utf8_lossy(slice).into_owned()));
    }

    Err(AppError::FetchError("Too many redirects".to_string()))
}

async fn fetch_robots_disallow(client: &Client, origin: &str) -> Vec<String> {
    let Ok(url) = validate_and_resolve_url(&format!("{origin}/robots.txt")).await else {
        return Vec::new();
    };
    let Ok(resp) = client.get(url).send().await else {
        return Vec::new();
    };
    if !resp.status().is_success() {
        return Vec::new();
    }
    let Ok(body) = resp.text().await else {
        return Vec::new();
    };
    parse_robots_disallow(&body)
}

pub fn parse_robots_disallow(robots_txt: &str) -> Vec<String> {
    let mut rules = Vec::new();
    let mut applies_to_us = false;

    for raw_line in robots_txt.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let lower = line.to_lowercase();
        if let Some(ua) = lower.strip_prefix("user-agent:") {
            let ua = ua.trim();
            applies_to_us = ua == "*" || ua.contains("Ageconbot");
        } else if applies_to_us {
            if let Some(path) = line.strip_prefix("Disallow:").or_else(|| line.strip_prefix("disallow:")) {
                let p = path.trim();
                if !p.is_empty() {
                    rules.push(p.to_string());
                }
            }
        }
    }

    rules
}

fn is_disallowed(path: &str, rules: &[String]) -> bool {
    rules.iter().any(|rule| path.starts_with(rule))
}

async fn fetch_sitemap_urls(client: &Client, origin: &str) -> Vec<String> {
    let Ok(url) = validate_and_resolve_url(&format!("{origin}/sitemap.xml")).await else {
        return Vec::new();
    };
    let Ok(resp) = client.get(url).send().await else {
        return Vec::new();
    };
    if !resp.status().is_success() {
        return Vec::new();
    }
    let Ok(body) = resp.text().await else {
        return Vec::new();
    };

    // Simple XML <loc> extraction without pulling in a full XML parser crate.
    let mut urls = Vec::new();
    for part in body.split("<loc>").skip(1) {
        if let Some(end) = part.find("</loc>") {
            let candidate = part[..end].trim().to_string();
            if candidate.starts_with("http://") || candidate.starts_with("https://") {
                urls.push(candidate);
                if urls.len() >= 30 {
                    break;
                }
            }
        }
    }
    urls
}

fn score_url_relevance(raw_url: &str) -> usize {
    let lower = raw_url.to_lowercase();
    RELEVANT_KEYWORDS
        .iter()
        .filter(|kw| lower.contains(*kw))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_robots_txt_disallow_rules() {
        let txt = r#"
            User-agent: *
            Disallow: /admin
            Disallow: /private/

            User-agent: OtherBot
            Disallow: /everything
        "#;
        let rules = parse_robots_disallow(txt);
        assert_eq!(rules, vec!["/admin", "/private/"]);
        assert!(is_disallowed("/admin/login", &rules));
        assert!(!is_disallowed("/services", &rules));
    }

    #[test]
    fn scores_relevant_business_urls_higher() {
        assert!(score_url_relevance("https://acme.com/services/pricing") > score_url_relevance("https://acme.com/blog/2024"));
    }
}
