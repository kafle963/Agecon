use std::env;

/// Application configuration loaded from environment variables.
/// Keeping config in one struct makes it easy to pass around safely.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub cors_origin: String,
    pub database_url: String,
    pub scan_max_pages: usize,
    pub scan_timeout_seconds: u64,
    pub scan_rate_limit_per_minute: usize,
    pub llm_api_key: Option<String>,
    pub llm_base_url: String,
    pub llm_model: String,
    pub smtp_host: Option<String>,
    pub smtp_port: u16,
    pub smtp_username: Option<String>,
    pub smtp_password: Option<String>,
    pub smtp_from: Option<String>,
    pub smtp_fallback_to: Option<String>,
    pub imap_host: Option<String>,
    pub imap_port: u16,
    pub imap_poll_seconds: u64,
    pub resend_api_key: Option<String>,
    pub resend_from: Option<String>,
    pub frontend_url: String,
    pub admin_api_key: Option<String>,
}

impl AppConfig {
    /// Load configuration from `.env` (if present) and system environment variables.
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();

        let llm_api_key = env::var("LLM_API_KEY")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let opt_env = |key: &str| {
            env::var(key)
                .ok()
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
        };

        let cors_origin = env::var("CORS_ORIGIN")
            .unwrap_or_else(|_| "http://localhost:3000".to_string())
            .trim()
            .trim_end_matches('/')
            .to_string();
        let cors_origin = if cors_origin.is_empty() {
            "*".to_string()
        } else {
            cors_origin
        };

        let smtp_username = opt_env("SMTP_USERNAME");
        let smtp_password = opt_env("SMTP_PASSWORD");
        let imap_enabled = env::var("IMAP_ENABLED")
            .map(|v| !matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "false" | "no"))
            .unwrap_or(true);
        let imap_host = if imap_enabled {
            opt_env("IMAP_HOST").or_else(|| {
                if smtp_username.is_some() && smtp_password.is_some() {
                    Some("imap.gmail.com".to_string())
                } else {
                    None
                }
            })
        } else {
            None
        };

        Self {
            host: env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: env::var("PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8000),
            cors_origin: cors_origin.clone(),
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost:5432/Agecon".to_string()),
            scan_max_pages: env::var("SCAN_MAX_PAGES")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8),
            scan_timeout_seconds: env::var("SCAN_TIMEOUT_SECONDS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(12),
            scan_rate_limit_per_minute: env::var("SCAN_RATE_LIMIT_PER_MINUTE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(10),
            llm_api_key,
            llm_base_url: env::var("LLM_BASE_URL")
                .unwrap_or_else(|_| "https://api.openai.com/v1".to_string()),
            llm_model: env::var("LLM_MODEL")
                .unwrap_or_else(|_| "gpt-4o-mini".to_string()),
            smtp_host: opt_env("SMTP_HOST"),
            smtp_port: env::var("SMTP_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(587),
            smtp_username,
            smtp_password,
            smtp_from: opt_env("SMTP_FROM"),
            smtp_fallback_to: opt_env("SMTP_FALLBACK_TO"),
            imap_host,
            imap_port: env::var("IMAP_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(993),
            imap_poll_seconds: env::var("IMAP_POLL_SECONDS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(20),
            resend_api_key: opt_env("RESEND_API_KEY"),
            resend_from: opt_env("RESEND_FROM"),
            frontend_url: opt_env("FRONTEND_URL").unwrap_or(cors_origin),
            admin_api_key: opt_env("ADMIN_API_KEY"),
        }
    }

    pub fn is_llm_configured(&self) -> bool {
        self.llm_api_key.is_some()
    }
}
