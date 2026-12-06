use chrono::Utc;
use serde_json::{json, Value};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::{
    errors::AppError,
    models::{AgentRequestEventRow, AgentResponseRow, BusinessCapability},
    schemas::{
        clamp_pagination, AgentRequestDetailDto, AgentRequestDto, AgentRequestEventDto,
        AgentRequestListResponse, AgentRequestResponsesDto, AgentResponseDto,
        BusinessCapabilityDto, BusinessProfileDto, CapabilityUsageStat, CreateBusinessRequest,
        DailyRequestVolume, InteractionAnalyticsDto, UpdateCapabilityRequest,
        UpsertCapabilityRequest,
    },
    services::capabilities::{self, sanitize_text},
};

#[derive(Debug, FromRow)]
struct JoinedAgentRequestRow {
    pub id: Uuid,
    pub agent_id: Uuid,
    pub agent_name: String,
    pub business_id: Uuid,
    pub business_name: String,
    pub capability_id: Uuid,
    pub capability_name: String,
    pub request_type: String,
    pub payload: sqlx::types::Json<Value>,
    pub status: String,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
}

fn capability_to_dto(c: BusinessCapability) -> BusinessCapabilityDto {
    BusinessCapabilityDto {
        id: c.id,
        business_id: c.business_id,
        capability_type: c.capability_type,
        name: c.name,
        description: c.description,
        input_schema: c.input_schema.0,
        required_fields: c.required_fields.0,
        optional_fields: c.optional_fields.0,
        is_enabled: c.is_enabled,
        owner_approved: c.owner_approved,
        created_at: c.created_at,
        updated_at: c.updated_at,
    }
}

fn joined_request_to_dto(r: JoinedAgentRequestRow) -> AgentRequestDto {
    AgentRequestDto {
        id: r.id,
        agent_id: r.agent_id,
        agent_name: r.agent_name,
        business_id: r.business_id,
        business_name: r.business_name,
        capability_id: r.capability_id,
        capability_name: r.capability_name,
        request_type: r.request_type,
        payload: r.payload.0,
        status: r.status,
        created_at: r.created_at,
        updated_at: r.updated_at,
    }
}

fn response_to_dto(r: AgentResponseRow) -> AgentResponseDto {
    AgentResponseDto {
        id: r.id,
        request_id: r.request_id,
        business_id: r.business_id,
        content: r.content,
        responding_user_id: r.responding_user_id,
        created_at: r.created_at,
    }
}

fn event_to_dto(e: AgentRequestEventRow) -> AgentRequestEventDto {
    AgentRequestEventDto {
        id: e.id,
        request_id: e.request_id,
        actor_type: e.actor_type,
        actor_id: e.actor_id,
        event_type: e.event_type,
        metadata: e.metadata.0,
        created_at: e.created_at,
    }
}

pub async fn create_business_manual(
    pool: &PgPool,
    req: &CreateBusinessRequest,
) -> Result<BusinessProfileDto, AppError> {
    let name = sanitize_text(&req.name);
    if name.is_empty() {
        return Err(AppError::BadRequest(
            "Business name cannot be empty".to_string(),
        ));
    }

    let website_url = sanitize_text(&req.website_url);
    if website_url.is_empty() {
        return Err(AppError::BadRequest(
            "Website URL cannot be empty".to_string(),
        ));
    }

    let id = Uuid::new_v4();
    let now = Utc::now();
    let is_approved = req.is_approved.unwrap_or(true);
    let is_publicly_discoverable = req.is_publicly_discoverable.unwrap_or(true);

    let slug_base: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let slug = if is_publicly_discoverable && !slug_base.is_empty() {
        Some(format!("{}-{}", slug_base, &id.simple().to_string()[..6]))
    } else {
        None
    };

    sqlx::query(
        r#"
        INSERT INTO businesses (
            id, name, website_url, description, industry, location,
            contact_email, is_approved, is_publicly_discoverable, public_slug,
            created_at, updated_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11)
        "#,
    )
    .bind(id)
    .bind(&name)
    .bind(&website_url)
    .bind(req.description.as_deref().map(sanitize_text).filter(|s| !s.is_empty()))
    .bind(req.industry.as_deref().map(sanitize_text).filter(|s| !s.is_empty()))
    .bind(req.location.as_deref().map(sanitize_text).filter(|s| !s.is_empty()))
    .bind(req.contact_email.as_deref().map(sanitize_text).filter(|s| !s.is_empty()))
    .bind(is_approved)
    .bind(is_publicly_discoverable)
    .bind(slug)
    .bind(now)
    .execute(pool)
    .await?;

    crate::database::get_business_detail(pool, id).await
}

pub async fn list_business_capabilities(
    pool: &PgPool,
    business_id: Uuid,
    only_enabled_approved: bool,
) -> Result<Vec<BusinessCapabilityDto>, AppError> {
    let exists: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM businesses WHERE id = $1")
        .bind(business_id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound(format!("Business {business_id} not found")));
    }

    let rows = if only_enabled_approved {
        sqlx::query_as::<_, BusinessCapability>(
            r#"
            SELECT * FROM business_capabilities
            WHERE business_id = $1 AND is_enabled = TRUE AND owner_approved = TRUE
            ORDER BY created_at ASC
            "#,
        )
        .bind(business_id)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as::<_, BusinessCapability>(
            r#"
            SELECT * FROM business_capabilities
            WHERE business_id = $1
            ORDER BY created_at ASC
            "#,
        )
        .bind(business_id)
        .fetch_all(pool)
        .await?
    };

    Ok(rows.into_iter().map(capability_to_dto).collect())
}

pub async fn get_business_capability(
    pool: &PgPool,
    business_id: Uuid,
    capability_id: Uuid,
) -> Result<BusinessCapabilityDto, AppError> {
    let row = sqlx::query_as::<_, BusinessCapability>(
        "SELECT * FROM business_capabilities WHERE id = $1 AND business_id = $2",
    )
    .bind(capability_id)
    .bind(business_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| {
        AppError::NotFound(format!(
            "Capability {capability_id} not found for business {business_id}"
        ))
    })?;

    Ok(capability_to_dto(row))
}

pub async fn upsert_business_capability(
    pool: &PgPool,
    business_id: Uuid,
    req: &UpsertCapabilityRequest,
) -> Result<BusinessCapabilityDto, AppError> {
    let exists: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM businesses WHERE id = $1")
        .bind(business_id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound(format!("Business {business_id} not found")));
    }

    let tpl = capabilities::get_template(req.capability_type.trim())?;
    let req_fields: Vec<String> = req.required_fields.clone().unwrap_or_else(|| {
        tpl.default_required_fields
            .iter()
            .map(|s| (*s).to_string())
            .collect()
    });
    let opt_fields: Vec<String> = req.optional_fields.clone().unwrap_or_else(|| {
        tpl.default_optional_fields
            .iter()
            .map(|s| (*s).to_string())
            .collect()
    });

    let (clean_req, clean_opt, schema) =
        capabilities::validate_capability_fields(tpl.capability_type, &req_fields, &opt_fields)?;

    let name = req
        .name
        .as_deref()
        .map(sanitize_text)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| tpl.default_name.to_string());
    let description = req
        .description
        .as_deref()
        .map(sanitize_text)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| tpl.default_description.to_string());
    let is_enabled = req.is_enabled.unwrap_or(true);
    let owner_approved = req.owner_approved.unwrap_or(true);

    let id = Uuid::new_v4();
    let now = Utc::now();

    let row = sqlx::query_as::<_, BusinessCapability>(
        r#"
        INSERT INTO business_capabilities (
            id, business_id, capability_type, name, description,
            input_schema, required_fields, optional_fields,
            is_enabled, owner_approved, created_at, updated_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11)
        ON CONFLICT (business_id, capability_type) DO UPDATE SET
            name = EXCLUDED.name,
            description = EXCLUDED.description,
            input_schema = EXCLUDED.input_schema,
            required_fields = EXCLUDED.required_fields,
            optional_fields = EXCLUDED.optional_fields,
            is_enabled = EXCLUDED.is_enabled,
            owner_approved = EXCLUDED.owner_approved,
            updated_at = NOW()
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(business_id)
    .bind(tpl.capability_type)
    .bind(&name)
    .bind(&description)
    .bind(sqlx::types::Json(schema))
    .bind(sqlx::types::Json(clean_req))
    .bind(sqlx::types::Json(clean_opt))
    .bind(is_enabled)
    .bind(owner_approved)
    .bind(now)
    .fetch_one(pool)
    .await?;

    Ok(capability_to_dto(row))
}

pub async fn update_business_capability(
    pool: &PgPool,
    business_id: Uuid,
    capability_id: Uuid,
    req: &UpdateCapabilityRequest,
) -> Result<BusinessCapabilityDto, AppError> {
    let existing = sqlx::query_as::<_, BusinessCapability>(
        "SELECT * FROM business_capabilities WHERE id = $1 AND business_id = $2",
    )
    .bind(capability_id)
    .bind(business_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| {
        AppError::NotFound(format!(
            "Capability {capability_id} not found for business {business_id}"
        ))
    })?;

    let req_fields = req
        .required_fields
        .clone()
        .unwrap_or_else(|| existing.required_fields.0.clone());
    let opt_fields = req
        .optional_fields
        .clone()
        .unwrap_or_else(|| existing.optional_fields.0.clone());

    let (clean_req, clean_opt, schema) = capabilities::validate_capability_fields(
        &existing.capability_type,
        &req_fields,
        &opt_fields,
    )?;

    let name = req
        .name
        .as_deref()
        .map(sanitize_text)
        .filter(|s| !s.is_empty())
        .unwrap_or(existing.name);
    let description = req
        .description
        .as_deref()
        .map(sanitize_text)
        .unwrap_or(existing.description);
    let is_enabled = req.is_enabled.unwrap_or(existing.is_enabled);
    let owner_approved = req.owner_approved.unwrap_or(existing.owner_approved);

    let updated = sqlx::query_as::<_, BusinessCapability>(
        r#"
        UPDATE business_capabilities
        SET name = $3,
            description = $4,
            input_schema = $5,
            required_fields = $6,
            optional_fields = $7,
            is_enabled = $8,
            owner_approved = $9,
            updated_at = NOW()
        WHERE id = $1 AND business_id = $2
        RETURNING *
        "#,
    )
    .bind(capability_id)
    .bind(business_id)
    .bind(name)
    .bind(description)
    .bind(sqlx::types::Json(schema))
    .bind(sqlx::types::Json(clean_req))
    .bind(sqlx::types::Json(clean_opt))
    .bind(is_enabled)
    .bind(owner_approved)
    .fetch_one(pool)
    .await?;

    Ok(capability_to_dto(updated))
}

pub async fn submit_agent_request(
    pool: &PgPool,
    agent_id: Uuid,
    business_id: Uuid,
    capability_id: Uuid,
    request_type: &str,
    sanitized_payload: Value,
    payload_hash: &str,
) -> Result<AgentRequestDto, AppError> {
    let mut tx = pool.begin().await?;

    // Duplicate submission protection: block identical active request within 5 minutes
    let dup: Option<(Uuid,)> = sqlx::query_as(
        r#"
        SELECT id FROM agent_requests
        WHERE agent_id = $1
          AND business_id = $2
          AND capability_id = $3
          AND payload_hash = $4
          AND status NOT IN ('rejected', 'closed')
          AND created_at > NOW() - INTERVAL '5 minutes'
        LIMIT 1
        "#,
    )
    .bind(agent_id)
    .bind(business_id)
    .bind(capability_id)
    .bind(payload_hash)
    .fetch_optional(&mut *tx)
    .await?;

    if let Some((existing_id,)) = dup {
        return Err(AppError::Conflict(format!(
            "Duplicate request detected; an identical active request ({existing_id}) was already submitted recently."
        )));
    }

    let request_id = Uuid::new_v4();
    let now = Utc::now();

    sqlx::query(
        r#"
        INSERT INTO agent_requests (
            id, agent_id, business_id, capability_id,
            request_type, payload, payload_hash, status,
            created_at, updated_at
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, 'submitted', $8, $8)
        "#,
    )
    .bind(request_id)
    .bind(agent_id)
    .bind(business_id)
    .bind(capability_id)
    .bind(request_type)
    .bind(sqlx::types::Json(sanitized_payload))
    .bind(payload_hash)
    .bind(now)
    .execute(&mut *tx)
    .await?;

    let event_id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO agent_request_events (
            id, request_id, actor_type, actor_id, event_type, metadata, created_at
        )
        VALUES ($1, $2, 'agent', $3, 'request_submitted', $4, $5)
        "#,
    )
    .bind(event_id)
    .bind(request_id)
    .bind(agent_id.to_string())
    .bind(sqlx::types::Json(json!({
        "request_type": request_type,
        "capability_id": capability_id,
        "business_id": business_id
    })))
    .bind(now)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    fetch_joined_request(pool, request_id).await
}

async fn fetch_joined_request(pool: &PgPool, request_id: Uuid) -> Result<AgentRequestDto, AppError> {
    let row = sqlx::query_as::<_, JoinedAgentRequestRow>(
        r#"
        SELECT
            r.id,
            r.agent_id,
            a.name AS agent_name,
            r.business_id,
            b.name AS business_name,
            r.capability_id,
            c.name AS capability_name,
            r.request_type,
            r.payload,
            r.status,
            r.created_at,
            r.updated_at
        FROM agent_requests r
        JOIN registered_agents a ON a.id = r.agent_id
        JOIN businesses b ON b.id = r.business_id
        JOIN business_capabilities c ON c.id = r.capability_id
        WHERE r.id = $1
        "#,
    )
    .bind(request_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Request {request_id} not found")))?;

    Ok(joined_request_to_dto(row))
}

pub async fn list_agent_requests_for_agent(
    pool: &PgPool,
    agent_id: Uuid,
    status_filter: Option<&str>,
    business_id_filter: Option<Uuid>,
    page: Option<i64>,
    page_size: Option<i64>,
) -> Result<AgentRequestListResponse, AppError> {
    let (p, ps, offset) = clamp_pagination(page, page_size);
    let status_clean = status_filter.map(str::trim).filter(|s| !s.is_empty());

    let (total,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM agent_requests r
        WHERE r.agent_id = $1
          AND ($2::text IS NULL OR r.status = $2)
          AND ($3::uuid IS NULL OR r.business_id = $3)
        "#,
    )
    .bind(agent_id)
    .bind(status_clean)
    .bind(business_id_filter)
    .fetch_one(pool)
    .await?;

    let rows = sqlx::query_as::<_, JoinedAgentRequestRow>(
        r#"
        SELECT
            r.id, r.agent_id, a.name AS agent_name,
            r.business_id, b.name AS business_name,
            r.capability_id, c.name AS capability_name,
            r.request_type, r.payload, r.status,
            r.created_at, r.updated_at
        FROM agent_requests r
        JOIN registered_agents a ON a.id = r.agent_id
        JOIN businesses b ON b.id = r.business_id
        JOIN business_capabilities c ON c.id = r.capability_id
        WHERE r.agent_id = $1
          AND ($2::text IS NULL OR r.status = $2)
          AND ($3::uuid IS NULL OR r.business_id = $3)
        ORDER BY r.created_at DESC
        LIMIT $4 OFFSET $5
        "#,
    )
    .bind(agent_id)
    .bind(status_clean)
    .bind(business_id_filter)
    .bind(ps)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok(AgentRequestListResponse {
        page: p,
        page_size: ps,
        total,
        items: rows.into_iter().map(joined_request_to_dto).collect(),
    })
}

pub async fn get_agent_request_for_agent(
    pool: &PgPool,
    agent_id: Uuid,
    request_id: Uuid,
) -> Result<AgentRequestDto, AppError> {
    let dto = fetch_joined_request(pool, request_id).await?;
    if dto.agent_id != agent_id {
        return Err(AppError::Forbidden(
            "You do not have permission to access another agent's request".to_string(),
        ));
    }
    Ok(dto)
}

pub async fn get_agent_request_responses_for_agent(
    pool: &PgPool,
    agent_id: Uuid,
    request_id: Uuid,
) -> Result<AgentRequestResponsesDto, AppError> {
    let req = get_agent_request_for_agent(pool, agent_id, request_id).await?;
    let rows = sqlx::query_as::<_, AgentResponseRow>(
        "SELECT * FROM agent_responses WHERE request_id = $1 ORDER BY created_at ASC",
    )
    .bind(request_id)
    .fetch_all(pool)
    .await?;

    Ok(AgentRequestResponsesDto {
        request_id: req.id,
        status: req.status,
        responses: rows.into_iter().map(response_to_dto).collect(),
    })
}

pub async fn list_incoming_requests(
    pool: &PgPool,
    business_id_filter: Option<Uuid>,
    status_filter: Option<&str>,
    page: Option<i64>,
    page_size: Option<i64>,
) -> Result<AgentRequestListResponse, AppError> {
    let (p, ps, offset) = clamp_pagination(page, page_size);
    let status_clean = status_filter.map(str::trim).filter(|s| !s.is_empty());

    let (total,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*)
        FROM agent_requests r
        WHERE ($1::uuid IS NULL OR r.business_id = $1)
          AND ($2::text IS NULL OR r.status = $2)
        "#,
    )
    .bind(business_id_filter)
    .bind(status_clean)
    .fetch_one(pool)
    .await?;

    let rows = sqlx::query_as::<_, JoinedAgentRequestRow>(
        r#"
        SELECT
            r.id, r.agent_id, a.name AS agent_name,
            r.business_id, b.name AS business_name,
            r.capability_id, c.name AS capability_name,
            r.request_type, r.payload, r.status,
            r.created_at, r.updated_at
        FROM agent_requests r
        JOIN registered_agents a ON a.id = r.agent_id
        JOIN businesses b ON b.id = r.business_id
        JOIN business_capabilities c ON c.id = r.capability_id
        WHERE ($1::uuid IS NULL OR r.business_id = $1)
          AND ($2::text IS NULL OR r.status = $2)
        ORDER BY r.created_at DESC
        LIMIT $3 OFFSET $4
        "#,
    )
    .bind(business_id_filter)
    .bind(status_clean)
    .bind(ps)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok(AgentRequestListResponse {
        page: p,
        page_size: ps,
        total,
        items: rows.into_iter().map(joined_request_to_dto).collect(),
    })
}

pub async fn get_incoming_request_detail(
    pool: &PgPool,
    request_id: Uuid,
) -> Result<AgentRequestDetailDto, AppError> {
    let request = fetch_joined_request(pool, request_id).await?;

    let responses = sqlx::query_as::<_, AgentResponseRow>(
        "SELECT * FROM agent_responses WHERE request_id = $1 ORDER BY created_at ASC",
    )
    .bind(request_id)
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(response_to_dto)
    .collect();

    let events = sqlx::query_as::<_, AgentRequestEventRow>(
        "SELECT * FROM agent_request_events WHERE request_id = $1 ORDER BY created_at ASC",
    )
    .bind(request_id)
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(event_to_dto)
    .collect();

    Ok(AgentRequestDetailDto {
        request,
        responses,
        events,
    })
}

pub async fn transition_request_status(
    pool: &PgPool,
    request_id: Uuid,
    target_status: &str,
    actor_id: &str,
    reason: Option<&str>,
) -> Result<AgentRequestDto, AppError> {
    let mut tx = pool.begin().await?;

    let current: Option<(String,)> =
        sqlx::query_as("SELECT status FROM agent_requests WHERE id = $1 FOR UPDATE")
            .bind(request_id)
            .fetch_optional(&mut *tx)
            .await?;

    let Some((current_status,)) = current else {
        return Err(AppError::NotFound(format!("Request {request_id} not found")));
    };

    let valid = matches!(
        (current_status.as_str(), target_status),
        ("submitted", "under_review" | "accepted" | "rejected" | "closed")
            | ("under_review", "accepted" | "rejected" | "closed")
            | ("accepted", "answered" | "closed")
            | ("answered", "closed")
            | ("rejected", "closed")
    );

    if !valid {
        return Err(AppError::BadRequest(format!(
            "Invalid status transition from '{current_status}' to '{target_status}'"
        )));
    }

    let event_type = match target_status {
        "under_review" => "request_under_review",
        "accepted" => "request_accepted",
        "rejected" => "request_rejected",
        "closed" => "request_closed",
        _ => {
            return Err(AppError::BadRequest(format!(
                "Unsupported target status '{target_status}'"
            )))
        }
    };

    sqlx::query("UPDATE agent_requests SET status = $2, updated_at = NOW() WHERE id = $1")
        .bind(request_id)
        .bind(target_status)
        .execute(&mut *tx)
        .await?;

    let meta = json!({
        "from_status": current_status,
        "to_status": target_status,
        "reason": reason.map(sanitize_text)
    });

    sqlx::query(
        r#"
        INSERT INTO agent_request_events (
            id, request_id, actor_type, actor_id, event_type, metadata, created_at
        )
        VALUES ($1, $2, 'business_owner', $3, $4, $5, NOW())
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(request_id)
    .bind(actor_id)
    .bind(event_type)
    .bind(sqlx::types::Json(meta))
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    fetch_joined_request(pool, request_id).await
}

pub async fn create_business_response(
    pool: &PgPool,
    request_id: Uuid,
    content: &str,
    responding_user_id: &str,
) -> Result<AgentResponseDto, AppError> {
    let clean_content = sanitize_text(content);
    if clean_content.is_empty() {
        return Err(AppError::BadRequest(
            "Response content cannot be empty".to_string(),
        ));
    }
    if clean_content.len() > 4000 {
        return Err(AppError::BadRequest(
            "Response content cannot exceed 4000 characters".to_string(),
        ));
    }

    let mut tx = pool.begin().await?;

    let req_row: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT business_id, status FROM agent_requests WHERE id = $1 FOR UPDATE",
    )
    .bind(request_id)
    .fetch_optional(&mut *tx)
    .await?;

    let Some((business_id, current_status)) = req_row else {
        return Err(AppError::NotFound(format!("Request {request_id} not found")));
    };

    if current_status == "closed" || current_status == "rejected" {
        return Err(AppError::BadRequest(format!(
            "Cannot add response to a request with status '{current_status}'"
        )));
    }

    let resp_id = Uuid::new_v4();
    let now = Utc::now();

    let inserted = sqlx::query_as::<_, AgentResponseRow>(
        r#"
        INSERT INTO agent_responses (id, request_id, business_id, content, responding_user_id, created_at)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING *
        "#,
    )
    .bind(resp_id)
    .bind(request_id)
    .bind(business_id)
    .bind(&clean_content)
    .bind(responding_user_id)
    .bind(now)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query("UPDATE agent_requests SET status = 'answered', updated_at = NOW() WHERE id = $1")
        .bind(request_id)
        .execute(&mut *tx)
        .await?;

    sqlx::query(
        r#"
        INSERT INTO agent_request_events (
            id, request_id, actor_type, actor_id, event_type, metadata, created_at
        )
        VALUES ($1, $2, 'business_owner', $3, 'response_created', $4, $5)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(request_id)
    .bind(responding_user_id)
    .bind(sqlx::types::Json(json!({
        "response_id": resp_id,
        "previous_status": current_status
    })))
    .bind(now)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(response_to_dto(inserted))
}

pub async fn get_interaction_analytics(
    pool: &PgPool,
    business_id_filter: Option<Uuid>,
) -> Result<InteractionAnalyticsDto, AppError> {
    let counts: (i64, i64, i64, i64, i64, i64) = sqlx::query_as(
        r#"
        SELECT
            COUNT(*)::bigint AS total_requests,
            COUNT(*) FILTER (WHERE status IN ('submitted', 'under_review'))::bigint AS pending_requests,
            COUNT(*) FILTER (WHERE status = 'accepted')::bigint AS accepted_requests,
            COUNT(*) FILTER (WHERE status = 'rejected')::bigint AS rejected_requests,
            COUNT(*) FILTER (WHERE status = 'answered')::bigint AS answered_requests,
            COUNT(*) FILTER (WHERE status = 'closed')::bigint AS closed_requests
        FROM agent_requests
        WHERE ($1::uuid IS NULL OR business_id = $1)
        "#,
    )
    .bind(business_id_filter)
    .fetch_one(pool)
    .await?;

    let volume_rows: Vec<(String, i64)> = sqlx::query_as(
        r#"
        SELECT TO_CHAR(DATE_TRUNC('day', created_at), 'YYYY-MM-DD') AS day,
               COUNT(*)::bigint AS count
        FROM agent_requests
        WHERE ($1::uuid IS NULL OR business_id = $1)
          AND created_at >= NOW() - INTERVAL '14 days'
        GROUP BY DATE_TRUNC('day', created_at)
        ORDER BY DATE_TRUNC('day', created_at) ASC
        "#,
    )
    .bind(business_id_filter)
    .fetch_all(pool)
    .await?;

    let cap_rows: Vec<(String, String, i64)> = sqlx::query_as(
        r#"
        SELECT c.capability_type, c.name, COUNT(*)::bigint AS count
        FROM agent_requests r
        JOIN business_capabilities c ON c.id = r.capability_id
        WHERE ($1::uuid IS NULL OR r.business_id = $1)
        GROUP BY c.capability_type, c.name
        ORDER BY count DESC
        LIMIT 10
        "#,
    )
    .bind(business_id_filter)
    .fetch_all(pool)
    .await?;

    Ok(InteractionAnalyticsDto {
        total_requests: counts.0,
        pending_requests: counts.1,
        accepted_requests: counts.2,
        rejected_requests: counts.3,
        answered_requests: counts.4,
        closed_requests: counts.5,
        daily_volume: volume_rows
            .into_iter()
            .map(|(date, count)| DailyRequestVolume { date, count })
            .collect(),
        top_capabilities: cap_rows
            .into_iter()
            .map(|(capability_type, capability_name, count)| CapabilityUsageStat {
                capability_type,
                capability_name,
                count,
            })
            .collect(),
    })
}
