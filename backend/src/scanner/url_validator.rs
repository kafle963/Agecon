use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use tokio::net::lookup_host;
use url::Url;

use crate::errors::AppError;

/// Validates URL syntax, scheme (HTTP/HTTPS only), and blocks obvious local hostnames.
/// Does NOT perform DNS resolution yet (useful for fast sync checks and unit tests).
pub fn validate_url_syntax(raw_url: &str) -> Result<Url, AppError> {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidUrl("URL cannot be empty".to_string()));
    }

    let parsed = Url::parse(trimmed)
        .map_err(|e| AppError::InvalidUrl(format!("Could not parse URL: {e}")))?;

    match parsed.scheme() {
        "http" | "https" => {}
        other => {
            return Err(AppError::InvalidUrl(format!(
                "Only http and https URLs are allowed (got '{other}')"
            )))
        }
    }

    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(AppError::UnsafeUrl(
            "URLs containing embedded credentials are not allowed".to_string(),
        ));
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| AppError::InvalidUrl("URL must include a hostname".to_string()))?
        .to_lowercase();

    if is_blocked_hostname(&host) {
        return Err(AppError::UnsafeUrl(format!(
            "Hostname '{host}' is blocked for security reasons"
        )));
    }

    // If the host is already an IP literal, validate it immediately.
    if let Ok(ip) = host.trim_matches(|c| c == '[' || c == ']').parse::<IpAddr>() {
        if !is_safe_ip(ip) {
            return Err(AppError::UnsafeUrl(format!(
                "IP address '{ip}' is private or reserved"
            )));
        }
    }

    Ok(parsed)
}

/// Full SSRF protection: validates URL syntax AND resolves DNS to ensure every
/// resolved IP address is a public, routable internet address.
pub async fn validate_and_resolve_url(raw_url: &str) -> Result<Url, AppError> {
    let parsed = validate_url_syntax(raw_url)?;

    let host = parsed
        .host_str()
        .ok_or_else(|| AppError::InvalidUrl("Missing hostname".to_string()))?;
    let port = parsed.port_or_known_default().unwrap_or(80);

    let addrs = lookup_host((host, port))
        .await
        .map_err(|e| AppError::FetchError(format!("DNS lookup failed for '{host}': {e}")))?;

    let mut resolved_any = false;
    for socket_addr in addrs {
        resolved_any = true;
        if !is_safe_ip(socket_addr.ip()) {
            return Err(AppError::UnsafeUrl(format!(
                "Host '{host}' resolves to a private or reserved IP ({})",
                socket_addr.ip()
            )));
        }
    }

    if !resolved_any {
        return Err(AppError::FetchError(format!(
            "No IP addresses found for '{host}'"
        )));
    }

    Ok(parsed)
}

fn is_blocked_hostname(host: &str) -> bool {
    let h = host.trim_end_matches('.');
    h == "localhost"
        || h.ends_with(".localhost")
        || h.ends_with(".local")
        || h.ends_with(".internal")
        || h == "metadata.google.internal"
}

/// Returns `true` only if `ip` is a globally routable public IP address.
pub fn is_safe_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_safe_ipv4(v4),
        IpAddr::V6(v6) => is_safe_ipv6(v6),
    }
}

fn is_safe_ipv4(ip: Ipv4Addr) -> bool {
    if ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_unspecified()
        || ip.is_multicast()
    {
        return false;
    }

    let octets = ip.octets();
    // 100.64.0.0/10 (Carrier-Grade NAT / shared address space)
    if octets[0] == 100 && (octets[1] & 0b1100_0000) == 64 {
        return false;
    }
    // 0.0.0.0/8 ("this network")
    if octets[0] == 0 {
        return false;
    }

    true
}

fn is_safe_ipv6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return is_safe_ipv4(v4);
    }

    if ip.is_loopback() || ip.is_unspecified() || ip.is_multicast() {
        return false;
    }

    let segments = ip.segments();
    // fc00::/7 (Unique Local Addresses)
    if (segments[0] & 0xfe00) == 0xfc00 {
        return false;
    }
    // fe80::/10 (Link-local)
    if (segments[0] & 0xffc0) == 0xfe80 {
        return false;
    }
    // 64:ff9b::/96 (NAT64)
    if segments[0] == 0x0064 && segments[1] == 0xff9b {
        return false;
    }
    // 2002::/16 (6to4 tunneling)
    if segments[0] == 0x2002 {
        return false;
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_valid_public_https_url() {
        let url = validate_url_syntax("https://example.com/about").unwrap();
        assert_eq!(url.scheme(), "https");
        assert_eq!(url.host_str(), Some("example.com"));
    }

    #[test]
    fn rejects_non_http_schemes() {
        assert!(validate_url_syntax("file:///etc/passwd").is_err());
        assert!(validate_url_syntax("ftp://example.com").is_err());
        assert!(validate_url_syntax("javascript:alert(1)").is_err());
    }

    #[test]
    fn rejects_localhost_and_internal_hosts() {
        assert!(validate_url_syntax("http://localhost:8000").is_err());
        assert!(validate_url_syntax("http://api.localhost").is_err());
        assert!(validate_url_syntax("http://service.internal").is_err());
        assert!(validate_url_syntax("http://printer.local").is_err());
    }

    #[test]
    fn rejects_private_and_metadata_ips() {
        assert!(validate_url_syntax("http://127.0.0.1:8080").is_err());
        assert!(validate_url_syntax("http://10.0.0.1").is_err());
        assert!(validate_url_syntax("http://172.16.0.5").is_err());
        assert!(validate_url_syntax("http://192.168.1.1").is_err());
        assert!(validate_url_syntax("http://169.254.169.254/latest/meta-data/").is_err());
        assert!(validate_url_syntax("http://[::1]:3000").is_err());
    }

    #[test]
    fn rejects_embedded_credentials() {
        assert!(validate_url_syntax("https://user:pass@example.com").is_err());
    }
}
