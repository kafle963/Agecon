use serde_json::json;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::errors::AppError;

#[derive(Debug, Clone, FromRow)]
pub struct BusinessFactMatch {
    pub id: Uuid,
    pub content: String,
    pub source_url: Option<String>,
    pub rank: f32,
}

/// Full-text search across a business's scanned services, FAQs, and extracted source excerpts
/// using PostgreSQL `websearch_to_tsquery`.
pub async fn search_business_facts(
    pool: &PgPool,
    business_id: Uuid,
    question: &str,
) -> Result<Vec<BusinessFactMatch>, AppError> {
    let facts = sqlx::query_as::<_, BusinessFactMatch>(
        r#"
        WITH q AS (SELECT websearch_to_tsquery('english', $2) AS query)
        SELECT id, content, source_url, rank FROM (
            SELECT
                s.id,
                trim(
                    coalesce(s.name, '') ||
                    CASE WHEN coalesce(s.pricing, '') <> '' THEN ' (Pricing: ' || s.pricing || ')' ELSE '' END ||
                    CASE WHEN coalesce(s.description, '') <> '' THEN ' - ' || s.description ELSE '' END
                ) AS content,
                s.source_url,
                ts_rank(s.tsv, q.query)::real AS rank
            FROM business_services s, q
            WHERE s.business_id = $1 AND s.tsv @@ q.query

            UNION ALL

            SELECT
                f.id,
                'Q: ' || coalesce(f.question, '') || ' A: ' || coalesce(f.answer, '') AS content,
                f.source_url,
                ts_rank(f.tsv, q.query)::real AS rank
            FROM business_faqs f, q
            WHERE f.business_id = $1 AND f.tsv @@ q.query

            UNION ALL

            SELECT
                e.id,
                coalesce(e.field_name, 'fact') || ': ' || coalesce(e.excerpt, '') AS content,
                NULLIF(e.source_url, '') AS source_url,
                ts_rank(e.tsv, q.query)::real AS rank
            FROM extracted_sources e, q
            WHERE e.business_id = $1
              AND coalesce(e.excerpt, '') <> ''
              AND e.tsv @@ q.query
        ) combined
        WHERE content <> ''
        ORDER BY rank DESC
        LIMIT 5
        "#,
    )
    .bind(business_id)
    .bind(question)
    .fetch_all(pool)
    .await?;

    Ok(facts)
}

/// Persists every agent query attempt (question, retrieved fact IDs, answer, sources, and escalation status)
/// so accuracy can be evaluated across test questions.
pub async fn record_agent_query_log(
    pool: &PgPool,
    business_id: Uuid,
    agent_id: Option<Uuid>,
    question: &str,
    retrieved_fact_ids: &[Uuid],
    answer: Option<&str>,
    sources: &[String],
    answered: bool,
    needs_owner: bool,
) {
    let _ = sqlx::query(
        r#"
        INSERT INTO agent_query_logs
            (id, business_id, agent_id, question, retrieved_fact_ids, answer, sources, answered, needs_owner)
        VALUES
            ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(business_id)
    .bind(agent_id)
    .bind(question)
    .bind(json!(retrieved_fact_ids))
    .bind(answer)
    .bind(json!(sources))
    .bind(answered)
    .bind(needs_owner)
    .execute(pool)
    .await;
}

#[derive(Debug, Clone, FromRow)]
pub struct EmailReplyTarget {
    pub request_id: Uuid,
    pub business_id: Uuid,
    pub contact_email: Option<String>,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmailReplyAction {
    Yes,
    No,
    Spam,
    Message(String),
}

pub async fn set_request_reply_token(
    pool: &PgPool,
    request_id: Uuid,
    token: &str,
) -> Result<(), AppError> {
    sqlx::query("UPDATE agent_requests SET reply_token = $2 WHERE id = $1")
        .bind(request_id)
        .bind(token)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn find_request_by_reply_token(
    pool: &PgPool,
    token: &str,
) -> Result<Option<EmailReplyTarget>, AppError> {
    let row = sqlx::query_as::<_, EmailReplyTarget>(
        r#"
        SELECT
            r.id AS request_id,
            r.business_id,
            b.contact_email,
            r.status
        FROM agent_requests r
        JOIN businesses b ON b.id = r.business_id
        WHERE r.reply_token = $1
        "#,
    )
    .bind(token)
    .fetch_optional(pool)
    .await?;

    Ok(row)
}

/// Applies a verified owner email reply to an `agent_requests` row, records an
/// `agent_responses` message (or spam flag event), and clears `reply_token` so it is single-use.
pub async fn apply_email_reply(
    pool: &PgPool,
    request_id: Uuid,
    business_id: Uuid,
    action: EmailReplyAction,
) -> Result<(), AppError> {
    let (new_status, response_text, event_type, summary) = match action {
        EmailReplyAction::Yes => (
            "accepted",
            Some("Confirmed: Yes.".to_string()),
            "email_reply_yes",
            "Owner confirmed via email reply (YES)",
        ),
        EmailReplyAction::No => (
            "rejected",
            Some("Confirmed: No.".to_string()),
            "email_reply_no",
            "Owner declined via email reply (NO)",
        ),
        EmailReplyAction::Spam => (
            "rejected",
            None,
            "spam_flagged",
            "Owner flagged request as SPAM via email reply",
        ),
        EmailReplyAction::Message(msg) => (
            "answered",
            Some(msg),
            "email_reply_answered",
            "Owner replied directly via email",
        ),
    };

    if let Some(text) = response_text {
        sqlx::query(
            r#"
            INSERT INTO agent_responses (id, request_id, business_id, responder_name, response_text)
            VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(request_id)
        .bind(business_id)
        .bind("Owner (Email)")
        .bind(text)
        .execute(pool)
        .await?;
    }

    sqlx::query(
        r#"
        UPDATE agent_requests
        SET status = $2, reply_token = NULL, updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(request_id)
    .bind(new_status)
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO agent_request_events (id, request_id, event_type, actor_type, summary)
        VALUES ($1, $2, $3, 'business_owner', $4)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(request_id)
    .bind(event_type)
    .bind(summary)
    .execute(pool)
    .await?;

    Ok(())
}
