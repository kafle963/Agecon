use lettre::{
    message::header::ContentType,
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};
use serde_json::Value;

use crate::{config::AppConfig, schemas::AgentRequestDto};

fn friendly_request_noun(request_type: &str) -> &'static str {
    match request_type {
        "submit_enquiry" => "enquiry",
        "request_quotation" => "quote request",
        "ask_question" => "question",
        "request_appointment" => "appointment request",
        "request_additional_info" => "information request",
        _ => "request",
    }
}

fn friendly_field_label(key: &str) -> String {
    match key {
        "subject" => "Subject".to_string(),
        "message" => "Message".to_string(),
        "question" => "Question".to_string(),
        "context" => "Context".to_string(),
        "contact_name" => "Name".to_string(),
        "contact_email" => "Reply Email".to_string(),
        "company" => "Company".to_string(),
        "phone" => "Phone".to_string(),
        "service_name" => "Service".to_string(),
        "project_summary" => "Project Details".to_string(),
        "budget_range" => "Budget".to_string(),
        "timeline" => "Timeline".to_string(),
        "quantity" => "Quantity".to_string(),
        "purpose" => "Purpose".to_string(),
        "preferred_date" => "Preferred Date".to_string(),
        "preferred_time" => "Preferred Time".to_string(),
        "timezone" => "Timezone".to_string(),
        "notes" => "Notes".to_string(),
        "topic" => "Topic".to_string(),
        "details" => "Details".to_string(),
        "format_preference" => "Preferred Format".to_string(),
        other => other.replace('_', " "),
    }
}

/// Formats an incoming agent request into a plain, human-friendly email `(subject, body)`
/// without raw JSON or technical jargon.
pub fn format_human_email(request: &AgentRequestDto, frontend_url: &str) -> (String, String) {
    let noun = friendly_request_noun(&request.request_type);
    let review_url = format!(
        "{}/interactions/{}",
        frontend_url.trim_end_matches('/'),
        request.id
    );

    let sender_name = request
        .payload
        .get("contact_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let subject_hint = request
        .payload
        .get("subject")
        .or_else(|| request.payload.get("topic"))
        .or_else(|| request.payload.get("service_name"))
        .or_else(|| request.payload.get("purpose"))
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let subject = match subject_hint {
        Some(hint) => format!("New {noun} for {}: {hint}", request.business_name),
        None => format!("New {noun} for {}", request.business_name),
    };

    let mut lines = Vec::new();
    lines.push(format!("Hi {} team,", request.business_name));
    lines.push(String::new());
    match sender_name {
        Some(name) => lines.push(format!(
            "You have a new {noun} from {name} (sent via {}):",
            request.agent_name
        )),
        None => lines.push(format!(
            "You have a new {noun} sent via {}:",
            request.agent_name
        )),
    }
    lines.push(String::new());

    if let Some(obj) = request.payload.as_object() {
        for (k, v) in obj {
            let label = friendly_field_label(k);
            let value_str = match v {
                Value::String(s) => s.clone(),
                Value::Number(n) => n.to_string(),
                other => other.to_string(),
            };
            if k == "message" || k == "project_summary" || k == "question" || k == "details" {
                lines.push(format!("{label}:"));
                lines.push(value_str);
                lines.push(String::new());
            } else {
                lines.push(format!("{label}: {value_str}"));
            }
        }
    }

    lines.push("----------------------------------------".to_string());
    lines.push("Reply directly to this email to respond (or reply YES, NO, or SPAM).".to_string());
    lines.push("Or review in your dashboard:".to_string());
    lines.push(review_url);

    (subject, lines.join("\n"))
}

/// Builds a Gmail plus-addressed Reply-To address: `local+req_<token>@domain`.
pub fn build_plus_reply_address(base_email: &str, token: &str) -> Option<String> {
    let trimmed = base_email.trim();
    let (local, domain) = trimmed.split_once('@')?;
    let clean_local = local.split('+').next().unwrap_or(local);
    if clean_local.is_empty() || domain.is_empty() || token.trim().is_empty() {
        return None;
    }
    Some(format!("{clean_local}+{token}@{domain}"))
}

/// Sends an asynchronous email notification to the business's `contact_email`
/// (or `SMTP_FALLBACK_TO`) via Gmail / standard STARTTLS SMTP when configured,
/// or falls back to the free Resend HTTP API (`RESEND_API_KEY`, 3,000 emails/mo free).
/// Includes `Reply-To: <inbox>+req_<token>@gmail.com` when `reply_token` is provided.
/// Never fails or blocks the API response if email is unconfigured or unreachable.
pub fn spawn_request_notification(
    config: AppConfig,
    recipient_email: Option<String>,
    request: AgentRequestDto,
    reply_token: Option<String>,
) {
    let to_addr = recipient_email
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s.contains('@'))
        .or_else(|| config.smtp_fallback_to.clone())
        .or_else(|| config.smtp_username.clone());

    let Some(to_addr) = to_addr else {
        return;
    };

    let (subject, body) = format_human_email(&request, &config.frontend_url);

    // 1. Prefer SMTP (supports Gmail +req_<token> Reply-To & IMAP polling)
    if let (Some(host), Some(username), Some(password)) = (
        config.smtp_host.clone(),
        config.smtp_username.clone(),
        config.smtp_password.clone(),
    ) {
        let from_addr = config.smtp_from.clone().unwrap_or_else(|| username.clone());
        let reply_to_addr = reply_token
            .as_deref()
            .and_then(|tok| build_plus_reply_address(&username, tok));

        tokio::spawn(async move {
            let mut builder = Message::builder()
                .from(match from_addr.parse() {
                    Ok(a) => a,
                    Err(err) => {
                        tracing::warn!(error = %err, "Invalid SMTP_FROM address");
                        return;
                    }
                })
                .to(match to_addr.parse() {
                    Ok(a) => a,
                    Err(err) => {
                        tracing::warn!(error = %err, "Invalid recipient email address");
                        return;
                    }
                })
                .subject(subject)
                .header(ContentType::TEXT_PLAIN);

            if let Some(ref rt) = reply_to_addr {
                if let Ok(parsed_rt) = rt.parse() {
                    builder = builder.reply_to(parsed_rt);
                }
            }

            let email = match builder.body(body) {
                Ok(m) => m,
                Err(err) => {
                    tracing::warn!(error = %err, "Failed to build notification email");
                    return;
                }
            };

            let creds = Credentials::new(username, password);
            let mailer = match AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&host) {
                Ok(builder) => builder.port(config.smtp_port).credentials(creds).build(),
                Err(err) => {
                    tracing::warn!(error = %err, "Failed to initialize SMTP transport");
                    return;
                }
            };

            if let Err(err) = mailer.send(email).await {
                tracing::warn!(error = %err, request_id = %request.id, "Failed to send request notification email");
            } else {
                tracing::info!(request_id = %request.id, to = %to_addr, "Sent request notification email via SMTP");
            }
        });
        return;
    }

    // 2. Fallback: Free Resend HTTP API (3,000 emails/month free, no SMTP port required)
    if let Some(api_key) = config.resend_api_key.clone() {
        let from_addr = config
            .resend_from
            .clone()
            .unwrap_or_else(|| "Agecon <onboarding@resend.dev>".to_string());
        let reply_to = reply_token
            .as_deref()
            .and_then(|tok| config.smtp_username.as_deref().and_then(|u| build_plus_reply_address(u, tok)));

        tokio::spawn(async move {
            let client = match reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(15))
                .build()
            {
                Ok(c) => c,
                Err(_) => return,
            };

            let mut payload = serde_json::json!({
                "from": from_addr,
                "to": [to_addr],
                "subject": subject,
                "text": body,
            });
            if let Some(rt) = reply_to {
                payload["reply_to"] = serde_json::Value::String(rt);
            }

            match client
                .post("https://api.resend.com/emails")
                .bearer_auth(api_key)
                .json(&payload)
                .send()
                .await
            {
                Ok(resp) if resp.status().is_success() => {
                    tracing::info!(request_id = %request.id, to = %to_addr, "Sent request notification email via Resend");
                }
                Ok(resp) => {
                    let status = resp.status();
                    let err_text = resp.text().await.unwrap_or_default();
                    tracing::warn!(request_id = %request.id, %status, error = %err_text, "Resend API email failed");
                }
                Err(err) => {
                    tracing::warn!(request_id = %request.id, error = %err, "Resend API request failed");
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn formats_human_readable_email_without_json_jargon() {
        let req = AgentRequestDto {
            id: Uuid::new_v4(),
            agent_id: Uuid::new_v4(),
            agent_name: "creator".into(),
            business_id: Uuid::new_v4(),
            business_name: "devil".into(),
            capability_id: Uuid::new_v4(),
            capability_name: "Submit Business Enquiry".into(),
            request_type: "submit_enquiry".into(),
            payload: json!({
                "contact_name": "Alex",
                "contact_email": "alex@example.com",
                "subject": "Campaign Quote",
                "message": "Looking for 5 creator videos next month."
            }),
            status: "submitted".into(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        let (subject, body) = format_human_email(&req, "http://localhost:3000");
        assert_eq!(subject, "New enquiry for devil: Campaign Quote");
        assert!(body.contains("Hi devil team,"));
        assert!(body.contains("Reply Email: alex@example.com"));
        assert!(body.contains("Looking for 5 creator videos next month."));
        assert!(!body.contains('{'));
        assert!(!body.contains("submit_enquiry"));
    }
}
