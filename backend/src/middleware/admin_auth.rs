use axum::{
    body::Body,
    extract::State,
    http::{header, Request, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{errors::AppError, handlers::AppState};

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn extract_admin_key(req: &Request<Body>) -> Option<&str> {
    if let Some(val) = req.headers().get("x-admin-key").and_then(|v| v.to_str().ok()) {
        let trimmed = val.trim();
        if !trimmed.is_empty() {
            return Some(trimmed);
        }
    }
    if let Some(auth) = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
    {
        if let Some(token) = auth.strip_prefix("Bearer ").or_else(|| auth.strip_prefix("bearer ")) {
            let trimmed = token.trim();
            if !trimmed.is_empty() {
                return Some(trimmed);
            }
        }
    }
    None
}

/// Protects owner/admin control-plane routes with `ADMIN_API_KEY` when configured.
pub async fn require_admin_auth(
    State(state): State<AppState>,
    req: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    if let Some(expected) = state.config.admin_api_key.as_deref() {
        let provided = extract_admin_key(&req).ok_or_else(|| {
            AppError::Unauthorized("Admin authentication required".to_string())
        })?;
        if !constant_time_eq(provided.as_bytes(), expected.as_bytes()) {
            return Err(AppError::Unauthorized("Invalid admin credentials".to_string()));
        }
    }
    Ok(next.run(req).await)
}

/// Adds baseline security headers to every HTTP response.
pub async fn security_headers(req: Request<Body>, next: Next) -> impl IntoResponse {
    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        "nosniff".parse().expect("valid static header"),
    );
    headers.insert(
        header::X_FRAME_OPTIONS,
        "DENY".parse().expect("valid static header"),
    );
    headers.insert(
        header::HeaderName::from_static("referrer-policy"),
        "no-referrer".parse().expect("valid static header"),
    );
    if res.status() == StatusCode::UNAUTHORIZED {
        headers.insert(
            header::WWW_AUTHENTICATE,
            "Bearer".parse().expect("valid static header"),
        );
    }
    res
}
