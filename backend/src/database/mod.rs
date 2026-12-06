use chrono::Utc;
use sqlx::{postgres::PgPoolOptions, PgPool};
use url::Url;
use uuid::Uuid;

pub mod v4_interactions;
pub use v4_interactions::*;
pub mod v5_query;
pub use v5_query::*;

use crate::{
    errors::AppError,
    models::{
        AgentActivityLog, AgentApiKey, Business, BusinessAgentPermission, BusinessFAQ,
        BusinessService, ExtractedSource, PortfolioItem, RegisteredAgent, ScanJob,
    },
    schemas::{
        clamp_pagination, compute_readiness, AgentActivityLogDto, AgentBusinessListResponse,
        AgentBusinessSummaryDto, AgentKeySummaryDto, AgentUsageDto, BusinessPermissionDto,
        BusinessProfileDto, BusinessSummaryDto, DashboardSummaryDto, ExtractedSourceDto, FaqDto,
        LlmExtractedProfile, PortfolioItemDto, RegisterAgentRequest, RegisterAgentResponse,
        RegisteredAgentDto, RotateKeyResponse, ScanJobResponse, ServiceDto, UpdateBusinessRequest,
    },
    services::agent_auth,
};

/// Creates the PostgreSQL connection pool and runs embedded SQLx migrations.
pub async fn init_pool_and_migrate(database_url: &str) -> anyhow::Result<PgPool> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

pub async fn create_scan_job(pool: &PgPool, target_url: &str) -> Result<ScanJob, AppError> {
    let id = Uuid::new_v4();
    let now = Utc::now();

    let job = sqlx::query_as::<_, ScanJob>(
        r#"
        INSERT INTO scan_jobs (id, target_url, status, started_at, created_at)
        VALUES ($1, $2, 'running', $3, $3)
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(target_url)
    .bind(now)
    .fetch_one(pool)
    .await?;

    Ok(job)
}

pub async fn complete_scan_job_success(
    pool: &PgPool,
    scan_id: Uuid,
    website_id: Uuid,
    business_id: Uuid,
    pages_scanned: i32,
    llm_used: bool,
    warning_message: Option<String>,
) -> Result<ScanJob, AppError> {
    let job = sqlx::query_as::<_, ScanJob>(
        r#"
        UPDATE scan_jobs
        SET status = 'completed',
            website_id = $2,
            business_id = $3,
            pages_scanned = $4,
            llm_used = $5,
            warning_message = $6,
            completed_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(scan_id)
    .bind(website_id)
    .bind(business_id)
    .bind(pages_scanned)
    .bind(llm_used)
    .bind(warning_message)
    .fetch_one(pool)
    .await?;

    Ok(job)
}

pub async fn fail_scan_job(
    pool: &PgPool,
    scan_id: Uuid,
    error_message: &str,
) -> Result<(), AppError> {
    sqlx::query(
        r#"
        UPDATE scan_jobs
        SET status = 'failed',
            error_message = $2,
            completed_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(scan_id)
    .bind(error_message)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_scan_job(pool: &PgPool, scan_id: Uuid) -> Result<ScanJobResponse, AppError> {
    let job = sqlx::query_as::<_, ScanJob>("SELECT * FROM scan_jobs WHERE id = $1")
        .bind(scan_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Scan job {scan_id} not found")))?;

    Ok(scan_to_response(job))
}

pub async fn save_extracted_business(
    pool: &PgPool,
    scan_id: Uuid,
    target_url: &str,
    extracted: &LlmExtractedProfile,
) -> Result<(Uuid, Uuid), AppError> {
    let mut tx = pool.begin().await?;

    let business_id = Uuid::new_v4();
    let website_id = Uuid::new_v4();

    let domain = Url::parse(target_url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_else(|| target_url.to_string());

    let fallback_name = extracted
        .name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&domain)
        .to_string();

    sqlx::query(
        r#"
        INSERT INTO businesses (
            id, name, website_url, description, industry, location,
            contact_email, phone, business_hours, social_links, is_approved
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, FALSE)
        "#,
    )
    .bind(business_id)
    .bind(&fallback_name)
    .bind(target_url)
    .bind(&extracted.description)
    .bind(&extracted.industry)
    .bind(&extracted.location)
    .bind(&extracted.contact_email)
    .bind(&extracted.phone)
    .bind(sqlx::types::Json(&extracted.business_hours))
    .bind(sqlx::types::Json(&extracted.social_links))
    .execute(&mut *tx)
    .await?;

    let (website_id,): (Uuid,) = sqlx::query_as(
        r#"
        INSERT INTO websites (id, business_id, url, domain, last_scanned_at)
        VALUES ($1, $2, $3, $4, NOW())
        ON CONFLICT (url) DO UPDATE
        SET business_id = EXCLUDED.business_id,
            last_scanned_at = NOW()
        RETURNING id
        "#,
    )
    .bind(website_id)
    .bind(business_id)
    .bind(target_url)
    .bind(&domain)
    .fetch_one(&mut *tx)
    .await?;

    for svc in &extracted.services {
        sqlx::query(
            r#"
            INSERT INTO business_services (id, business_id, name, description, pricing, source_url)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(business_id)
        .bind(&svc.name)
        .bind(&svc.description)
        .bind(&svc.pricing)
        .bind(&svc.source_url)
        .execute(&mut *tx)
        .await?;
    }

    for item in &extracted.portfolio_items {
        sqlx::query(
            r#"
            INSERT INTO portfolio_items (id, business_id, title, description, url, source_url)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(business_id)
        .bind(&item.title)
        .bind(&item.description)
        .bind(&item.url)
        .bind(&item.source_url)
        .execute(&mut *tx)
        .await?;
    }

    for faq in &extracted.faqs {
        sqlx::query(
            r#"
            INSERT INTO business_faqs (id, business_id, question, answer, source_url)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(business_id)
        .bind(&faq.question)
        .bind(&faq.answer)
        .bind(&faq.source_url)
        .execute(&mut *tx)
        .await?;
    }

    for src in &extracted.sources {
        sqlx::query(
            r#"
            INSERT INTO extracted_sources (id, scan_job_id, business_id, field_name, source_url, excerpt)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(scan_id)
        .bind(business_id)
        .bind(&src.field_name)
        .bind(&src.source_url)
        .bind(&src.excerpt)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok((website_id, business_id))
}

pub async fn list_businesses(pool: &PgPool) -> Result<Vec<BusinessSummaryDto>, AppError> {
    let rows = sqlx::query_as::<_, Business>(
        "SELECT * FROM businesses ORDER BY updated_at DESC LIMIT 100",
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|b| BusinessSummaryDto {
            id: b.id,
            name: b.name,
            website_url: b.website_url,
            industry: b.industry,
            location: b.location,
            is_approved: b.is_approved,
            is_publicly_discoverable: b.is_publicly_discoverable,
            public_slug: b.public_slug,
            updated_at: b.updated_at,
        })
        .collect())
}

pub async fn get_business_detail(
    pool: &PgPool,
    business_id: Uuid,
) -> Result<BusinessProfileDto, AppError> {
    let b = sqlx::query_as::<_, Business>("SELECT * FROM businesses WHERE id = $1")
        .bind(business_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Business {business_id} not found")))?;

    let services = sqlx::query_as::<_, BusinessService>(
        "SELECT * FROM business_services WHERE business_id = $1 ORDER BY created_at ASC",
    )
    .bind(business_id)
    .fetch_all(pool)
    .await?;

    let portfolio_items = sqlx::query_as::<_, PortfolioItem>(
        "SELECT * FROM portfolio_items WHERE business_id = $1 ORDER BY created_at ASC",
    )
    .bind(business_id)
    .fetch_all(pool)
    .await?;

    let faqs = sqlx::query_as::<_, BusinessFAQ>(
        "SELECT * FROM business_faqs WHERE business_id = $1 ORDER BY created_at ASC",
    )
    .bind(business_id)
    .fetch_all(pool)
    .await?;

    let sources = sqlx::query_as::<_, ExtractedSource>(
        "SELECT * FROM extracted_sources WHERE business_id = $1 ORDER BY created_at ASC",
    )
    .bind(business_id)
    .fetch_all(pool)
    .await?;

    let service_dtos: Vec<ServiceDto> = services
        .into_iter()
        .map(|s| ServiceDto {
            id: Some(s.id),
            name: s.name,
            description: s.description,
            pricing: s.pricing,
            source_url: s.source_url,
        })
        .collect();

    let portfolio_dtos: Vec<PortfolioItemDto> = portfolio_items
        .into_iter()
        .map(|p| PortfolioItemDto {
            id: Some(p.id),
            title: p.title,
            description: p.description,
            url: p.url,
            source_url: p.source_url,
        })
        .collect();

    let faq_dtos: Vec<FaqDto> = faqs
        .into_iter()
        .map(|f| FaqDto {
            id: Some(f.id),
            question: f.question,
            answer: f.answer,
            source_url: f.source_url,
        })
        .collect();

    let source_dtos: Vec<ExtractedSourceDto> = sources
        .into_iter()
        .map(|s| ExtractedSourceDto {
            field_name: s.field_name,
            source_url: s.source_url,
            excerpt: s.excerpt,
        })
        .collect();

    let readiness = compute_readiness(
        &b.name,
        &b.description,
        &b.industry,
        &b.location,
        &b.contact_email,
        &b.phone,
        &b.business_hours.0,
        &service_dtos,
        &faq_dtos,
        b.is_approved,
    );

    Ok(BusinessProfileDto {
        id: b.id,
        name: b.name,
        website_url: b.website_url,
        description: b.description,
        industry: b.industry,
        location: b.location,
        contact_email: b.contact_email,
        phone: b.phone,
        business_hours: b.business_hours.0,
        social_links: b.social_links.0,
        is_approved: b.is_approved,
        is_publicly_discoverable: b.is_publicly_discoverable,
        public_slug: b.public_slug,
        services: service_dtos,
        portfolio_items: portfolio_dtos,
        faqs: faq_dtos,
        sources: source_dtos,
        readiness,
        created_at: b.created_at,
        updated_at: b.updated_at,
    })
}

pub async fn update_business(
    pool: &PgPool,
    business_id: Uuid,
    payload: &UpdateBusinessRequest,
) -> Result<BusinessProfileDto, AppError> {
    let mut tx = pool.begin().await?;

    let slug = payload
        .public_slug
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(slugify)
        .or_else(|| {
            if payload.is_publicly_discoverable {
                Some(format!("{}-{}", slugify(&payload.name), &business_id.to_string()[..6]))
            } else {
                None
            }
        });

    let updated = sqlx::query(
        r#"
        UPDATE businesses
        SET name = $2,
            website_url = $3,
            description = $4,
            industry = $5,
            location = $6,
            contact_email = $7,
            phone = $8,
            business_hours = $9,
            social_links = $10,
            is_approved = $11,
            is_publicly_discoverable = $12,
            public_slug = COALESCE($13, public_slug),
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(business_id)
    .bind(payload.name.trim())
    .bind(payload.website_url.trim())
    .bind(&payload.description)
    .bind(&payload.industry)
    .bind(&payload.location)
    .bind(&payload.contact_email)
    .bind(&payload.phone)
    .bind(sqlx::types::Json(&payload.business_hours))
    .bind(sqlx::types::Json(&payload.social_links))
    .bind(payload.is_approved)
    .bind(payload.is_publicly_discoverable)
    .bind(slug)
    .execute(&mut *tx)
    .await?;

    if updated.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Business {business_id} not found")));
    }

    sqlx::query("DELETE FROM business_services WHERE business_id = $1")
        .bind(business_id)
        .execute(&mut *tx)
        .await?;
    for svc in &payload.services {
        if svc.name.trim().is_empty() {
            continue;
        }
        sqlx::query(
            r#"
            INSERT INTO business_services (id, business_id, name, description, pricing, source_url)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(business_id)
        .bind(svc.name.trim())
        .bind(&svc.description)
        .bind(&svc.pricing)
        .bind(&svc.source_url)
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query("DELETE FROM portfolio_items WHERE business_id = $1")
        .bind(business_id)
        .execute(&mut *tx)
        .await?;
    for item in &payload.portfolio_items {
        if item.title.trim().is_empty() {
            continue;
        }
        sqlx::query(
            r#"
            INSERT INTO portfolio_items (id, business_id, title, description, url, source_url)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(business_id)
        .bind(item.title.trim())
        .bind(&item.description)
        .bind(&item.url)
        .bind(&item.source_url)
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query("DELETE FROM business_faqs WHERE business_id = $1")
        .bind(business_id)
        .execute(&mut *tx)
        .await?;
    for faq in &payload.faqs {
        if faq.question.trim().is_empty() || faq.answer.trim().is_empty() {
            continue;
        }
        sqlx::query(
            r#"
            INSERT INTO business_faqs (id, business_id, question, answer, source_url)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(business_id)
        .bind(faq.question.trim())
        .bind(faq.answer.trim())
        .bind(&faq.source_url)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    get_business_detail(pool, business_id).await
}

pub async fn get_dashboard_summary(pool: &PgPool) -> Result<DashboardSummaryDto, AppError> {
    let total_websites_analyzed: (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM scan_jobs WHERE status = 'completed'")
            .fetch_one(pool)
            .await?;

    let total_profiles_created: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM businesses")
        .fetch_one(pool)
        .await?;

    let recent_jobs = sqlx::query_as::<_, ScanJob>(
        "SELECT * FROM scan_jobs ORDER BY created_at DESC LIMIT 8",
    )
    .fetch_all(pool)
    .await?;

    let last_analyzed_website = recent_jobs
        .iter()
        .find(|j| j.status == "completed")
        .map(|j| j.target_url.clone());

    let businesses = list_businesses(pool).await?;

    Ok(DashboardSummaryDto {
        total_websites_analyzed: total_websites_analyzed.0,
        total_profiles_created: total_profiles_created.0,
        last_analyzed_website,
        recent_scans: recent_jobs.into_iter().map(scan_to_response).collect(),
        businesses,
    })
}

pub fn scan_to_response(job: ScanJob) -> ScanJobResponse {
    ScanJobResponse {
        id: job.id,
        business_id: job.business_id,
        target_url: job.target_url,
        status: job.status,
        pages_scanned: job.pages_scanned,
        llm_used: job.llm_used,
        warning_message: job.warning_message,
        error_message: job.error_message,
        started_at: job.started_at,
        completed_at: job.completed_at,
        created_at: job.created_at,
    }
}

// --- Version 2: Public Agent Discovery & Audit Log Queries ---

pub fn slugify(input: &str) -> String {
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in input.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "business".to_string()
    } else {
        trimmed
    }
}

/// Lists ONLY businesses that are both approved AND explicitly marked as publicly discoverable.
pub async fn list_public_agent_businesses(
    pool: &PgPool,
    page: Option<i64>,
    page_size: Option<i64>,
    q: Option<&str>,
    industry: Option<&str>,
    service: Option<&str>,
) -> Result<AgentBusinessListResponse, AppError> {
    let (page, page_size, offset) = clamp_pagination(page, page_size);
    let q_pattern = q
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let industry_pattern = industry
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));
    let service_pattern = service
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let total: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(DISTINCT b.id)
        FROM businesses b
        LEFT JOIN business_services s ON s.business_id = b.id
        WHERE b.is_approved = TRUE
          AND b.is_publicly_discoverable = TRUE
          AND ($1::text IS NULL OR b.name ILIKE $1 OR COALESCE(b.description, '') ILIKE $1 OR COALESCE(b.industry, '') ILIKE $1)
          AND ($2::text IS NULL OR COALESCE(b.industry, '') ILIKE $2)
          AND ($3::text IS NULL OR s.name ILIKE $3 OR COALESCE(s.description, '') ILIKE $3)
        "#,
    )
    .bind(&q_pattern)
    .bind(&industry_pattern)
    .bind(&service_pattern)
    .fetch_one(pool)
    .await?;

    let rows = sqlx::query_as::<_, Business>(
        r#"
        SELECT DISTINCT b.*
        FROM businesses b
        LEFT JOIN business_services s ON s.business_id = b.id
        WHERE b.is_approved = TRUE
          AND b.is_publicly_discoverable = TRUE
          AND ($1::text IS NULL OR b.name ILIKE $1 OR COALESCE(b.description, '') ILIKE $1 OR COALESCE(b.industry, '') ILIKE $1)
          AND ($2::text IS NULL OR COALESCE(b.industry, '') ILIKE $2)
          AND ($3::text IS NULL OR s.name ILIKE $3 OR COALESCE(s.description, '') ILIKE $3)
        ORDER BY b.updated_at DESC
        LIMIT $4 OFFSET $5
        "#,
    )
    .bind(&q_pattern)
    .bind(&industry_pattern)
    .bind(&service_pattern)
    .bind(page_size)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    let items = rows
        .into_iter()
        .map(|b| AgentBusinessSummaryDto {
            id: b.id,
            slug: b.public_slug,
            name: b.name,
            website_url: b.website_url,
            description: b.description,
            industry: b.industry,
            location: b.location,
            updated_at: b.updated_at,
        })
        .collect();

    Ok(AgentBusinessListResponse {
        items,
        page,
        page_size,
        total: total.0,
    })
}

/// Fetches a business profile ONLY if it is approved for external agent access.
/// Unapproved profiles return `403 Forbidden` to prevent leaking private/draft data.
pub async fn get_approved_agent_business(
    pool: &PgPool,
    business_id: Uuid,
) -> Result<BusinessProfileDto, AppError> {
    let profile = get_business_detail(pool, business_id).await?;
    if !profile.is_approved {
        return Err(AppError::Forbidden(
            "Business profile is not approved for agent access".to_string(),
        ));
    }
    Ok(profile)
}

/// Fetches a publicly discoverable & approved business by its `public_slug` (or UUID string).
pub async fn get_public_business_by_slug_or_id(
    pool: &PgPool,
    slug_or_id: &str,
) -> Result<BusinessProfileDto, AppError> {
    if let Ok(uuid) = Uuid::parse_str(slug_or_id) {
        let profile = get_business_detail(pool, uuid).await?;
        if !profile.is_approved || !profile.is_publicly_discoverable {
            return Err(AppError::Forbidden(
                "Business profile is not publicly discoverable".to_string(),
            ));
        }
        return Ok(profile);
    }

    let b = sqlx::query_as::<_, Business>(
        "SELECT * FROM businesses WHERE public_slug = $1 AND is_approved = TRUE AND is_publicly_discoverable = TRUE",
    )
    .bind(slug_or_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Public business '{slug_or_id}' not found")))?;

    get_business_detail(pool, b.id).await
}

pub async fn record_agent_activity(
    pool: &PgPool,
    business_id: Option<Uuid>,
    interface_type: &str,
    endpoint_or_tool: &str,
    outcome: &str,
    status_code: i32,
) {
    record_agent_activity_with_agent(
        pool,
        business_id,
        None,
        interface_type,
        endpoint_or_tool,
        outcome,
        status_code,
    )
    .await;
}

pub async fn record_agent_activity_with_agent(
    pool: &PgPool,
    business_id: Option<Uuid>,
    agent_id: Option<Uuid>,
    interface_type: &str,
    endpoint_or_tool: &str,
    outcome: &str,
    status_code: i32,
) {
    let _ = sqlx::query(
        r#"
        INSERT INTO agent_activity_logs (id, business_id, agent_id, interface_type, endpoint_or_tool, outcome, status_code)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(business_id)
    .bind(agent_id)
    .bind(interface_type)
    .bind(endpoint_or_tool)
    .bind(outcome)
    .bind(status_code)
    .execute(pool)
    .await;
}

pub async fn list_agent_activity(
    pool: &PgPool,
    limit: i64,
) -> Result<Vec<AgentActivityLogDto>, AppError> {
    let rows = sqlx::query_as::<_, AgentActivityLog>(
        "SELECT * FROM agent_activity_logs ORDER BY created_at DESC LIMIT $1",
    )
    .bind(limit.clamp(1, 200))
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| AgentActivityLogDto {
            id: r.id,
            business_id: r.business_id,
            agent_id: r.agent_id,
            interface_type: r.interface_type,
            endpoint_or_tool: r.endpoint_or_tool,
            outcome: r.outcome,
            status_code: r.status_code,
            created_at: r.created_at,
        })
        .collect())
}

// --- Version 3: Agent Registry, API Key Auth, Permissions & Usage ---

pub async fn register_agent(
    pool: &PgPool,
    req: &RegisterAgentRequest,
) -> Result<RegisterAgentResponse, AppError> {
    let agent_id = Uuid::new_v4();
    let key_id = Uuid::new_v4();
    let rate_limit = req.rate_limit_per_minute.unwrap_or(60).clamp(1, 1000);
    let (plaintext, prefix, hash) = agent_auth::generate_api_key();

    let mut tx = pool.begin().await?;

    let agent = sqlx::query_as::<_, RegisteredAgent>(
        r#"
        INSERT INTO registered_agents (id, name, description, developer_name, developer_email, status, rate_limit_per_minute)
        VALUES ($1, $2, $3, $4, $5, 'active', $6)
        RETURNING *
        "#,
    )
    .bind(agent_id)
    .bind(req.name.trim())
    .bind(&req.description)
    .bind(req.developer_name.trim())
    .bind(req.developer_email.trim())
    .bind(rate_limit)
    .fetch_one(&mut *tx)
    .await?;

    let key = sqlx::query_as::<_, AgentApiKey>(
        r#"
        INSERT INTO agent_api_keys (id, agent_id, key_prefix, key_hash, status)
        VALUES ($1, $2, $3, $4, 'active')
        RETURNING *
        "#,
    )
    .bind(key_id)
    .bind(agent_id)
    .bind(&prefix)
    .bind(&hash)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(RegisterAgentResponse {
        agent: agent_to_dto(agent, vec![key]),
        api_key: plaintext,
    })
}

pub async fn list_registered_agents(pool: &PgPool) -> Result<Vec<RegisteredAgentDto>, AppError> {
    let agents = sqlx::query_as::<_, RegisteredAgent>(
        "SELECT * FROM registered_agents ORDER BY created_at DESC LIMIT 100",
    )
    .fetch_all(pool)
    .await?;

    let keys = sqlx::query_as::<_, AgentApiKey>(
        "SELECT * FROM agent_api_keys ORDER BY created_at DESC",
    )
    .fetch_all(pool)
    .await?;

    Ok(agents
        .into_iter()
        .map(|a| {
            let agent_keys = keys
                .iter()
                .filter(|k| k.agent_id == a.id)
                .cloned()
                .collect();
            agent_to_dto(a, agent_keys)
        })
        .collect())
}

pub async fn get_registered_agent(
    pool: &PgPool,
    agent_id: Uuid,
) -> Result<RegisteredAgentDto, AppError> {
    let agent = sqlx::query_as::<_, RegisteredAgent>(
        "SELECT * FROM registered_agents WHERE id = $1",
    )
    .bind(agent_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Registered agent {agent_id} not found")))?;

    let keys = sqlx::query_as::<_, AgentApiKey>(
        "SELECT * FROM agent_api_keys WHERE agent_id = $1 ORDER BY created_at DESC",
    )
    .bind(agent_id)
    .fetch_all(pool)
    .await?;

    Ok(agent_to_dto(agent, keys))
}

pub async fn rotate_agent_key(
    pool: &PgPool,
    agent_id: Uuid,
) -> Result<RotateKeyResponse, AppError> {
    let agent = sqlx::query_as::<_, RegisteredAgent>(
        "SELECT * FROM registered_agents WHERE id = $1",
    )
    .bind(agent_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Registered agent {agent_id} not found")))?;

    if agent.status != "active" {
        return Err(AppError::BadRequest(
            "Cannot rotate key for a revoked agent".to_string(),
        ));
    }

    let (plaintext, prefix, hash) = agent_auth::generate_api_key();
    let mut tx = pool.begin().await?;

    sqlx::query(
        "UPDATE agent_api_keys SET status = 'revoked', revoked_at = NOW() WHERE agent_id = $1 AND status = 'active'",
    )
    .bind(agent_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO agent_api_keys (id, agent_id, key_prefix, key_hash, status) VALUES ($1, $2, $3, $4, 'active')",
    )
    .bind(Uuid::new_v4())
    .bind(agent_id)
    .bind(&prefix)
    .bind(&hash)
    .execute(&mut *tx)
    .await?;

    sqlx::query("UPDATE registered_agents SET updated_at = NOW() WHERE id = $1")
        .bind(agent_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    Ok(RotateKeyResponse {
        agent_id,
        key_prefix: prefix,
        api_key: plaintext,
    })
}

pub async fn revoke_agent(pool: &PgPool, agent_id: Uuid) -> Result<RegisteredAgentDto, AppError> {
    let mut tx = pool.begin().await?;

    let res = sqlx::query(
        "UPDATE registered_agents SET status = 'revoked', updated_at = NOW() WHERE id = $1",
    )
    .bind(agent_id)
    .execute(&mut *tx)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Registered agent {agent_id} not found")));
    }

    sqlx::query(
        "UPDATE agent_api_keys SET status = 'revoked', revoked_at = NOW() WHERE agent_id = $1 AND status = 'active'",
    )
    .bind(agent_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    get_registered_agent(pool, agent_id).await
}

pub async fn authenticate_agent_by_key(
    pool: &PgPool,
    plaintext_key: &str,
) -> Result<RegisteredAgent, AppError> {
    let hash = agent_auth::hash_api_key(plaintext_key);

    let key_row = sqlx::query_as::<_, AgentApiKey>(
        "SELECT * FROM agent_api_keys WHERE key_hash = $1 AND status = 'active'",
    )
    .bind(&hash)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Invalid or revoked agent API key".to_string()))?;

    let agent = sqlx::query_as::<_, RegisteredAgent>(
        "SELECT * FROM registered_agents WHERE id = $1 AND status = 'active'",
    )
    .bind(key_row.agent_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::Unauthorized("Agent account is not active".to_string()))?;

    Ok(agent)
}

pub async fn increment_agent_usage(pool: &PgPool, agent_id: Uuid, key_hash: &str) {
    let _ = sqlx::query(
        "UPDATE registered_agents SET request_count = request_count + 1, last_used_at = NOW(), updated_at = NOW() WHERE id = $1",
    )
    .bind(agent_id)
    .execute(pool)
    .await;

    let _ = sqlx::query("UPDATE agent_api_keys SET last_used_at = NOW() WHERE key_hash = $1")
        .bind(key_hash)
        .execute(pool)
        .await;
}

pub async fn is_agent_permitted_for_business(
    pool: &PgPool,
    business_id: Uuid,
    agent_id: Uuid,
) -> Result<bool, AppError> {
    let row = sqlx::query_as::<_, BusinessAgentPermission>(
        "SELECT * FROM business_agent_permissions WHERE business_id = $1 AND agent_id = $2",
    )
    .bind(business_id)
    .bind(agent_id)
    .fetch_optional(pool)
    .await?;

    Ok(row.is_some_and(|p| p.is_allowed))
}

pub async fn set_business_agent_permission(
    pool: &PgPool,
    business_id: Uuid,
    agent_id: Uuid,
    is_allowed: bool,
) -> Result<BusinessPermissionDto, AppError> {
    // Validate both business and agent exist
    let b = sqlx::query_as::<_, Business>("SELECT * FROM businesses WHERE id = $1")
        .bind(business_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Business {business_id} not found")))?;

    let a = sqlx::query_as::<_, RegisteredAgent>("SELECT * FROM registered_agents WHERE id = $1")
        .bind(agent_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Registered agent {agent_id} not found")))?;

    let perm = sqlx::query_as::<_, BusinessAgentPermission>(
        r#"
        INSERT INTO business_agent_permissions (id, business_id, agent_id, is_allowed)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (business_id, agent_id) DO UPDATE
        SET is_allowed = EXCLUDED.is_allowed,
            updated_at = NOW()
        RETURNING *
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(business_id)
    .bind(agent_id)
    .bind(is_allowed)
    .fetch_one(pool)
    .await?;

    Ok(BusinessPermissionDto {
        business_id: b.id,
        business_name: b.name,
        agent_id: a.id,
        agent_name: a.name,
        is_allowed: perm.is_allowed,
        updated_at: perm.updated_at,
    })
}

pub async fn list_business_permissions(
    pool: &PgPool,
    business_id: Uuid,
) -> Result<Vec<BusinessPermissionDto>, AppError> {
    let b = sqlx::query_as::<_, Business>("SELECT * FROM businesses WHERE id = $1")
        .bind(business_id)
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Business {business_id} not found")))?;

    let agents = sqlx::query_as::<_, RegisteredAgent>(
        "SELECT * FROM registered_agents ORDER BY name ASC",
    )
    .fetch_all(pool)
    .await?;

    let perms = sqlx::query_as::<_, BusinessAgentPermission>(
        "SELECT * FROM business_agent_permissions WHERE business_id = $1",
    )
    .bind(business_id)
    .fetch_all(pool)
    .await?;

    Ok(agents
        .into_iter()
        .map(|a| {
            let found = perms.iter().find(|p| p.agent_id == a.id);
            BusinessPermissionDto {
                business_id: b.id,
                business_name: b.name.clone(),
                agent_id: a.id,
                agent_name: a.name,
                is_allowed: found.is_some_and(|p| p.is_allowed),
                updated_at: found.map(|p| p.updated_at).unwrap_or(a.updated_at),
            }
        })
        .collect())
}

pub async fn get_agent_usage(pool: &PgPool, agent_id: Uuid) -> Result<AgentUsageDto, AppError> {
    let agent = get_registered_agent(pool, agent_id).await?;

    let activity = sqlx::query_as::<_, AgentActivityLog>(
        "SELECT * FROM agent_activity_logs WHERE agent_id = $1 ORDER BY created_at DESC LIMIT 50",
    )
    .bind(agent_id)
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(|r| AgentActivityLogDto {
        id: r.id,
        business_id: r.business_id,
        agent_id: r.agent_id,
        interface_type: r.interface_type,
        endpoint_or_tool: r.endpoint_or_tool,
        outcome: r.outcome,
        status_code: r.status_code,
        created_at: r.created_at,
    })
    .collect();

    let perms = sqlx::query_as::<_, BusinessAgentPermission>(
        "SELECT * FROM business_agent_permissions WHERE agent_id = $1 AND is_allowed = TRUE",
    )
    .bind(agent_id)
    .fetch_all(pool)
    .await?;

    let businesses = list_businesses(pool).await?;
    let permitted_businesses = perms
        .into_iter()
        .filter_map(|p| {
            businesses.iter().find(|b| b.id == p.business_id).map(|b| {
                BusinessPermissionDto {
                    business_id: b.id,
                    business_name: b.name.clone(),
                    agent_id,
                    agent_name: agent.name.clone(),
                    is_allowed: p.is_allowed,
                    updated_at: p.updated_at,
                }
            })
        })
        .collect();

    Ok(AgentUsageDto {
        agent,
        recent_activity: activity,
        permitted_businesses,
    })
}

fn agent_to_dto(a: RegisteredAgent, keys: Vec<AgentApiKey>) -> RegisteredAgentDto {
    RegisteredAgentDto {
        id: a.id,
        name: a.name,
        description: a.description,
        developer_name: a.developer_name,
        developer_email: a.developer_email,
        status: a.status,
        rate_limit_per_minute: a.rate_limit_per_minute,
        request_count: a.request_count,
        last_used_at: a.last_used_at,
        created_at: a.created_at,
        updated_at: a.updated_at,
        keys: keys
            .into_iter()
            .map(|k| AgentKeySummaryDto {
                id: k.id,
                key_prefix: k.key_prefix,
                status: k.status,
                created_at: k.created_at,
                revoked_at: k.revoked_at,
                last_used_at: k.last_used_at,
            })
            .collect(),
    }
}
