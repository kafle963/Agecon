use axum::http::{header, HeaderMap};
use sha2::{Digest, Sha256};
use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::errors::AppError;

/// Generates a new Agecon API key (`agl_live_<64 hex chars>`), a safe display prefix,
/// and its SHA-256 hex digest. The plaintext key is returned once and never stored.
pub fn generate_api_key() -> (String, String, String) {
    let part1 = Uuid::new_v4().simple().to_string();
    let part2 = Uuid::new_v4().simple().to_string();
    let plaintext = format!("agl_live_{part1}{part2}");
    let prefix = format!("{}...", &plaintext[..15]);
    let hash = hash_api_key(&plaintext);
    (plaintext, prefix, hash)
}

/// Computes the lowercase hex SHA-256 hash of an API key.
pub fn hash_api_key(plaintext: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(plaintext.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Extracts an agent API key from `Authorization: Bearer <key>` or `X-Agent-Key: <key>`.
pub fn extract_api_key(headers: &HeaderMap) -> Option<String> {
    if let Some(auth) = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        let trimmed = auth.trim();
        if let Some(token) = trimmed
            .strip_prefix("Bearer ")
            .or_else(|| trimmed.strip_prefix("bearer "))
        {
            let t = token.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }

    if let Some(x_key) = headers.get("x-agent-key").and_then(|v| v.to_str().ok()) {
        let t = x_key.trim();
        if !t.is_empty() {
            return Some(t.to_string());
        }
    }

    None
}

/// Per-agent sliding-window rate limiter (60s window).
#[derive(Clone, Default)]
pub struct PerAgentRateLimiter {
    buckets: Arc<Mutex<HashMap<Uuid, VecDeque<Instant>>>>,
}

impl PerAgentRateLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn check(&self, agent_id: Uuid, max_per_minute: i32) -> Result<(), AppError> {
        let limit = max_per_minute.max(1) as usize;
        let window = Duration::from_secs(60);
        let now = Instant::now();

        let mut map = self.buckets.lock().await;
        let queue = map.entry(agent_id).or_default();

        while let Some(&front) = queue.front() {
            if now.duration_since(front) > window {
                queue.pop_front();
            } else {
                break;
            }
        }

        if queue.len() >= limit {
            return Err(AppError::RateLimited);
        }

        queue.push_back(now);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_hashed_key_without_exposing_plaintext_in_prefix() {
        let (plain, prefix, hash) = generate_api_key();
        assert!(plain.starts_with("agl_live_"));
        assert!(prefix.starts_with("agl_live_"));
        assert!(prefix.len() < plain.len());
        assert_eq!(hash.len(), 64);
        assert_eq!(hash, hash_api_key(&plain));
        assert_ne!(hash, plain);
    }

    #[test]
    fn extracts_key_from_bearer_or_x_agent_key() {
        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, "Bearer agl_live_abc".parse().unwrap());
        assert_eq!(extract_api_key(&headers).as_deref(), Some("agl_live_abc"));

        let mut headers2 = HeaderMap::new();
        headers2.insert("x-agent-key", "agl_live_xyz".parse().unwrap());
        assert_eq!(extract_api_key(&headers2).as_deref(), Some("agl_live_xyz"));
    }

    #[tokio::test]
    async fn enforces_per_agent_rate_limit() {
        let limiter = PerAgentRateLimiter::new();
        let a1 = Uuid::new_v4();
        let a2 = Uuid::new_v4();

        assert!(limiter.check(a1, 2).await.is_ok());
        assert!(limiter.check(a1, 2).await.is_ok());
        assert!(matches!(limiter.check(a1, 2).await, Err(AppError::RateLimited)));

        // Another agent has an independent bucket
        assert!(limiter.check(a2, 2).await.is_ok());
    }
}
