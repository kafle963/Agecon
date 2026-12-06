use sqlx::PgPool;

use crate::{
    config::AppConfig,
    database,
    errors::AppError,
    extractor::llm_extractor,
    scanner::{crawler, url_validator},
    schemas::ScanJobResponse,
    services::rate_limiter::RateLimiter,
};

/// Orchestrates a full website scan:
/// 1. Rate-limit check
/// 2. SSRF-safe URL validation & DNS resolution
/// 3. Create ScanJob in PostgreSQL
/// 4. Crawl public pages safely
/// 5. Extract structured profile (LLM or clear fallback)
/// 6. Persist Business, Website, Services, Portfolio, FAQs, and Sources
pub async fn run_website_scan(
    pool: &PgPool,
    config: &AppConfig,
    rate_limiter: &RateLimiter,
    raw_url: &str,
) -> Result<ScanJobResponse, AppError> {
    rate_limiter.check().await?;

    let validated_url = url_validator::validate_and_resolve_url(raw_url).await?;
    let target_url = validated_url.to_string();

    let job = database::create_scan_job(pool, &target_url).await?;

    let pages = match crawler::crawl_website(&validated_url, config).await {
        Ok(pages) => pages,
        Err(err) => {
            let _ = database::fail_scan_job(pool, job.id, &err.to_string()).await;
            return Err(err);
        }
    };

    let pages_scanned = pages.len() as i32;
    let outcome = llm_extractor::extract_profile(&pages, config).await;

    let (website_id, business_id) = match database::save_extracted_business(
        pool,
        job.id,
        &target_url,
        &outcome.profile,
    )
    .await
    {
        Ok(ids) => ids,
        Err(err) => {
            let _ = database::fail_scan_job(pool, job.id, &err.to_string()).await;
            return Err(err);
        }
    };

    let completed = database::complete_scan_job_success(
        pool,
        job.id,
        website_id,
        business_id,
        pages_scanned,
        outcome.llm_used,
        outcome.warning_message,
    )
    .await?;

    Ok(database::scan_to_response(completed))
}
