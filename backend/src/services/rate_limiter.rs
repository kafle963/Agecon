use std::{
    collections::VecDeque,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::Mutex;

use crate::errors::AppError;

/// Simple in-memory sliding-window rate limiter for scan requests.
/// Uses `Arc<Mutex<...>>` so it can be shared safely across async Axum handlers.
#[derive(Clone)]
pub struct RateLimiter {
    max_requests: usize,
    window: Duration,
    timestamps: Arc<Mutex<VecDeque<Instant>>>,
}

impl RateLimiter {
    pub fn new(max_requests: usize, window_seconds: u64) -> Self {
        Self {
            max_requests,
            window: Duration::from_secs(window_seconds),
            timestamps: Arc::new(Mutex::new(VecDeque::new())),
        }
    }

    pub async fn check(&self) -> Result<(), AppError> {
        let mut guard = self.timestamps.lock().await;
        let now = Instant::now();

        while let Some(&front) = guard.front() {
            if now.duration_since(front) > self.window {
                guard.pop_front();
            } else {
                break;
            }
        }

        if guard.len() >= self.max_requests {
            return Err(AppError::RateLimited);
        }

        guard.push_back(now);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn enforces_max_requests_in_window() {
        let limiter = RateLimiter::new(2, 60);
        assert!(limiter.check().await.is_ok());
        assert!(limiter.check().await.is_ok());
        assert!(matches!(limiter.check().await, Err(AppError::RateLimited)));
    }
}
