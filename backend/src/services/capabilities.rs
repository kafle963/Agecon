use serde::Serialize;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::errors::AppError;

pub const MAX_REQUEST_PAYLOAD_BYTES: usize = 16 * 1024;
pub const MAX_FIELD_STRING_LEN: usize = 2000;

pub const ALLOWED_CAPABILITY_TYPES: &[&str] = &[
    "submit_enquiry",
    "request_quotation",
    "ask_question",
    "request_appointment",
    "request_additional_info",
];

#[derive(Debug, Clone, Serialize)]
pub struct CapabilityTemplate {
    pub capability_type: &'static str,
    pub default_name: &'static str,
    pub default_description: &'static str,
    pub default_required_fields: &'static [&'static str],
    pub default_optional_fields: &'static [&'static str],
    pub allowed_fields: &'static [&'static str],
}

pub fn get_template(capability_type: &str) -> Result<CapabilityTemplate, AppError> {
    match capability_type {
        "submit_enquiry" => Ok(CapabilityTemplate {
            capability_type: "submit_enquiry",
            default_name: "Submit Business Enquiry",
            default_description: "Submit a general structured enquiry to the business.",
            default_required_fields: &["subject", "message", "contact_email"],
            default_optional_fields: &["contact_name", "company", "phone"],
            allowed_fields: &["subject", "message", "contact_email", "contact_name", "company", "phone"],
        }),
        "request_quotation" => Ok(CapabilityTemplate {
            capability_type: "request_quotation",
            default_name: "Request Service Quotation",
            default_description: "Request a non-binding service quotation or cost estimate.",
            default_required_fields: &["service_name", "project_summary", "contact_email"],
            default_optional_fields: &["budget_range", "timeline", "contact_name", "quantity"],
            allowed_fields: &[
                "service_name",
                "project_summary",
                "contact_email",
                "budget_range",
                "timeline",
                "contact_name",
                "quantity",
            ],
        }),
        "ask_question" => Ok(CapabilityTemplate {
            capability_type: "ask_question",
            default_name: "Ask Business Question",
            default_description: "Ask a structured question about services, policies, or offerings.",
            default_required_fields: &["question"],
            default_optional_fields: &["context", "contact_email", "contact_name"],
            allowed_fields: &["question", "context", "contact_email", "contact_name"],
        }),
        "request_appointment" => Ok(CapabilityTemplate {
            capability_type: "request_appointment",
            default_name: "Request Appointment",
            default_description: "Submit a non-binding appointment or consultation request for owner review.",
            default_required_fields: &["purpose", "preferred_date", "contact_email"],
            default_optional_fields: &["preferred_time", "timezone", "contact_name", "notes"],
            allowed_fields: &[
                "purpose",
                "preferred_date",
                "contact_email",
                "preferred_time",
                "timezone",
                "contact_name",
                "notes",
            ],
        }),
        "request_additional_info" => Ok(CapabilityTemplate {
            capability_type: "request_additional_info",
            default_name: "Request Additional Information",
            default_description: "Request supplementary information or documentation from the business.",
            default_required_fields: &["topic", "details"],
            default_optional_fields: &["contact_email", "format_preference"],
            allowed_fields: &["topic", "details", "contact_email", "format_preference"],
        }),
        other => Err(AppError::BadRequest(format!(
            "Unsupported capability_type '{other}'. Only predefined safe interaction capabilities are allowed."
        ))),
    }
}

pub fn list_templates() -> Vec<CapabilityTemplate> {
    ALLOWED_CAPABILITY_TYPES
        .iter()
        .filter_map(|t| get_template(t).ok())
        .collect()
}

/// Validates and normalizes `required_fields` and `optional_fields` against the predefined
/// safe field allowlist for `capability_type`. Rejects arbitrary or overlapping fields.
pub fn validate_capability_fields(
    capability_type: &str,
    required_fields: &[String],
    optional_fields: &[String],
) -> Result<(Vec<String>, Vec<String>, Value), AppError> {
    let tpl = get_template(capability_type)?;

    let mut req_out = Vec::new();
    for f in required_fields {
        let trimmed = f.trim();
        if !tpl.allowed_fields.contains(&trimmed) {
            return Err(AppError::BadRequest(format!(
                "Field '{trimmed}' is not permitted for capability '{capability_type}'"
            )));
        }
        if !req_out.iter().any(|x| x == trimmed) {
            req_out.push(trimmed.to_string());
        }
    }

    let mut opt_out = Vec::new();
    for f in optional_fields {
        let trimmed = f.trim();
        if !tpl.allowed_fields.contains(&trimmed) {
            return Err(AppError::BadRequest(format!(
                "Field '{trimmed}' is not permitted for capability '{capability_type}'"
            )));
        }
        if req_out.iter().any(|x| x == trimmed) {
            return Err(AppError::BadRequest(format!(
                "Field '{trimmed}' cannot be both required and optional"
            )));
        }
        if !opt_out.iter().any(|x| x == trimmed) {
            opt_out.push(trimmed.to_string());
        }
    }

    if req_out.is_empty() && opt_out.is_empty() {
        return Err(AppError::BadRequest(
            "Capability must declare at least one allowed field".to_string(),
        ));
    }

    let schema = build_input_schema(&req_out, &opt_out);
    Ok((req_out, opt_out, schema))
}

pub fn build_input_schema(required_fields: &[String], optional_fields: &[String]) -> Value {
    let mut properties = Map::new();
    for field in required_fields.iter().chain(optional_fields.iter()) {
        let prop = match field.as_str() {
            "quantity" => json!({
                "type": "integer",
                "minimum": 1,
                "description": "Requested quantity"
            }),
            "contact_email" => json!({
                "type": "string",
                "format": "email",
                "maxLength": MAX_FIELD_STRING_LEN,
                "description": "Contact email address"
            }),
            "preferred_date" => json!({
                "type": "string",
                "maxLength": 64,
                "description": "Preferred date (e.g. YYYY-MM-DD)"
            }),
            other => json!({
                "type": "string",
                "maxLength": MAX_FIELD_STRING_LEN,
                "description": format!("Structured field: {other}")
            }),
        };
        properties.insert(field.clone(), prop);
    }

    json!({
        "type": "object",
        "additionalProperties": false,
        "required": required_fields,
        "properties": properties
    })
}

/// Sanitizes string input by trimming whitespace and stripping unsafe control characters.
pub fn sanitize_text(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect::<String>()
        .trim()
        .to_string()
}

/// Strictly validates an incoming agent request payload against the capability's schema,
/// sanitizes all field values, enforces size limits, and returns `(sanitized_payload, payload_hash)`.
pub fn validate_and_sanitize_payload(
    required_fields: &[String],
    optional_fields: &[String],
    payload: &Value,
) -> Result<(Value, String), AppError> {
    let serialized_len = serde_json::to_vec(payload)
        .map_err(|e| AppError::BadRequest(format!("Invalid JSON payload: {e}")))?
        .len();
    if serialized_len > MAX_REQUEST_PAYLOAD_BYTES {
        return Err(AppError::PayloadTooLarge(format!(
            "Payload exceeds maximum allowed size of {MAX_REQUEST_PAYLOAD_BYTES} bytes"
        )));
    }

    let obj = payload
        .as_object()
        .ok_or_else(|| AppError::BadRequest("Request payload must be a JSON object".to_string()))?;

    // Reject unknown fields (strict schema enforcement)
    for key in obj.keys() {
        let is_req = required_fields.iter().any(|f| f == key);
        let is_opt = optional_fields.iter().any(|f| f == key);
        if !is_req && !is_opt {
            return Err(AppError::BadRequest(format!(
                "Unexpected field '{key}' is not defined in capability schema"
            )));
        }
    }

    let mut sanitized = Map::new();

    for req in required_fields {
        let val = obj.get(req).ok_or_else(|| {
            AppError::BadRequest(format!("Missing required field '{req}'"))
        })?;
        let clean = validate_field_value(req, val, true)?;
        sanitized.insert(req.clone(), clean);
    }

    for opt in optional_fields {
        if let Some(val) = obj.get(opt) {
            if !val.is_null() {
                let clean = validate_field_value(opt, val, false)?;
                sanitized.insert(opt.clone(), clean);
            }
        }
    }

    let clean_value = Value::Object(sanitized);
    let canonical = serde_json::to_string(&clean_value)
        .map_err(|e| AppError::BadRequest(format!("Failed to serialize payload: {e}")))?;
    let mut hasher = Sha256::new();
    hasher.update(canonical.as_bytes());
    let digest = hasher.finalize();
    let mut hash = String::with_capacity(digest.len() * 2);
    for b in digest {
        hash.push_str(&format!("{b:02x}"));
    }

    Ok((clean_value, hash))
}

fn validate_field_value(field: &str, val: &Value, is_required: bool) -> Result<Value, AppError> {
    if field == "quantity" {
        let num = val.as_i64().ok_or_else(|| {
            AppError::BadRequest("Field 'quantity' must be a positive integer".to_string())
        })?;
        if num < 1 || num > 1_000_000 {
            return Err(AppError::BadRequest(
                "Field 'quantity' must be between 1 and 1,000,000".to_string(),
            ));
        }
        return Ok(json!(num));
    }

    let s = val.as_str().ok_or_else(|| {
        AppError::BadRequest(format!("Field '{field}' must be a string"))
    })?;
    let clean = sanitize_text(s);

    if is_required && clean.is_empty() {
        return Err(AppError::BadRequest(format!(
            "Required field '{field}' cannot be empty"
        )));
    }
    if clean.len() > MAX_FIELD_STRING_LEN {
        return Err(AppError::BadRequest(format!(
            "Field '{field}' exceeds maximum length of {MAX_FIELD_STRING_LEN} characters"
        )));
    }
    if field == "contact_email" && !clean.is_empty() {
        if !clean.contains('@') || !clean.contains('.') || clean.contains(' ') {
            return Err(AppError::BadRequest(
                "Field 'contact_email' must be a valid email address".to_string(),
            ));
        }
    }

    Ok(Value::String(clean))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_arbitrary_capability_type_and_arbitrary_fields() {
        assert!(get_template("execute_shell").is_err());
        assert!(validate_capability_fields(
            "submit_enquiry",
            &["arbitrary_script".to_string()],
            &[],
        )
        .is_err());
    }

    #[test]
    fn validates_and_sanitizes_enquiry_payload() {
        let req = vec![
            "subject".to_string(),
            "message".to_string(),
            "contact_email".to_string(),
        ];
        let opt = vec!["contact_name".to_string()];

        let payload = json!({
            "subject": "  Pricing Question\x07 ",
            "message": "Hello,\nWe need a quote.",
            "contact_email": "agent@example.com",
            "contact_name": "Helper Bot"
        });

        let (clean, hash) = validate_and_sanitize_payload(&req, &opt, &payload).unwrap();
        assert_eq!(clean["subject"], "Pricing Question");
        assert_eq!(clean["message"], "Hello,\nWe need a quote.");
        assert_eq!(hash.len(), 64);
    }

    #[test]
    fn rejects_missing_required_or_unknown_fields() {
        let req = vec!["question".to_string()];
        let opt = vec!["context".to_string()];

        // Missing required
        assert!(validate_and_sanitize_payload(&req, &opt, &json!({})).is_err());
        // Unknown field
        assert!(validate_and_sanitize_payload(
            &req,
            &opt,
            &json!({"question": "Hours?", "evil": "rm -rf"})
        )
        .is_err());
    }

    #[test]
    fn rejects_oversized_payload() {
        let req = vec!["question".to_string()];
        let big = "a".repeat(MAX_REQUEST_PAYLOAD_BYTES + 100);
        let res = validate_and_sanitize_payload(&req, &[], &json!({ "question": big }));
        assert!(matches!(res, Err(AppError::PayloadTooLarge(_))));
    }

    #[test]
    fn supports_all_five_predefined_capabilities_and_validates_types() {
        assert_eq!(list_templates().len(), 5);

        // Overlapping required/optional field rejected
        assert!(validate_capability_fields(
            "ask_question",
            &["question".to_string()],
            &["question".to_string()],
        )
        .is_err());

        // Invalid email rejected
        let q_req = vec!["service_name".to_string(), "project_summary".to_string(), "contact_email".to_string()];
        let q_opt = vec!["quantity".to_string()];
        assert!(validate_and_sanitize_payload(
            &q_req,
            &q_opt,
            &json!({
                "service_name": "Audit",
                "project_summary": "Full review",
                "contact_email": "not-an-email"
            })
        )
        .is_err());

        // Valid quotation with integer quantity accepted
        let (clean, _) = validate_and_sanitize_payload(
            &q_req,
            &q_opt,
            &json!({
                "service_name": "Audit",
                "project_summary": "Full review",
                "contact_email": "buyer@acme.test",
                "quantity": 3
            }),
        )
        .unwrap();
        assert_eq!(clean["quantity"], 3);
    }
}
