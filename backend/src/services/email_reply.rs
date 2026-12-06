use std::sync::Arc;
use std::time::Duration;

use rustls::{ClientConfig, RootCertStore};
use sqlx::PgPool;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio_rustls::rustls::pki_types::ServerName;
use tokio_rustls::TlsConnector;

use crate::{
    config::AppConfig,
    database::{self, EmailReplyAction},
};

/// Extracts a `+req_<token>` single-use token from raw email headers (`To`, `Delivered-To`, etc.).
pub fn extract_reply_token(raw_headers: &str) -> Option<String> {
    let lower = raw_headers.to_ascii_lowercase();
    let idx = lower.find("+req_")?;
    let after_plus = &lower[idx + 1..];
    let token: String = after_plus
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    if token.len() >= 12 {
        Some(token)
    } else {
        None
    }
}

/// Extracts a bare lowercased email address from a `From:` header value
/// (e.g. `"Jane Doe <Jane@Example.com>"` -> `"jane@example.com"`).
pub fn extract_email_address(raw_from: &str) -> Option<String> {
    let candidate = if let (Some(start), Some(end)) = (raw_from.find('<'), raw_from.rfind('>')) {
        if start < end {
            &raw_from[start + 1..end]
        } else {
            raw_from
        }
    } else {
        raw_from
    };

    let trimmed = candidate.trim().trim_matches(|c| c == '"' || c == '\'');
    if trimmed.contains('@') && !trimmed.contains(char::is_whitespace) {
        Some(trimmed.to_ascii_lowercase())
    } else {
        None
    }
}

/// Strips quoted reply threads (`On ... wrote:`, Outlook dividers, `>` quotes, and signatures)
/// so only the owner's fresh reply text is saved.
pub fn strip_quoted_reply(raw_body: &str) -> String {
    let normalized = raw_body.replace("\r\n", "\n");
    let lines: Vec<&str> = normalized.lines().collect();
    let mut kept: Vec<&str> = Vec::new();

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();

        // Gmail / Apple Mail quote header: "On Thu, Dec 4, 2026 ... wrote:" (sometimes wrapped to next line)
        if lower.starts_with("on ") {
            let next_line = lines.get(idx + 1).map(|s| s.trim().to_ascii_lowercase()).unwrap_or_default();
            if lower.ends_with("wrote:") || next_line.ends_with("wrote:") {
                break;
            }
        }

        if trimmed.starts_with("-----Original Message-----")
            || trimmed.starts_with("________________________________")
            || trimmed == "--"
        {
            break;
        }

        if lower.starts_with("from:")
            && lines
                .get(idx + 1)
                .map(|s| s.trim().to_ascii_lowercase().starts_with("sent:"))
                .unwrap_or(false)
        {
            break;
        }

        if trimmed.starts_with('>') {
            continue;
        }

        kept.push(line);
    }

    kept.join("\n").trim().to_string()
}

/// Maps cleaned reply text to shortcut actions (`YES`, `NO`, `SPAM`) or a freeform message.
pub fn parse_reply_action(cleaned: &str) -> Option<EmailReplyAction> {
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        return None;
    }

    let normalized_word = trimmed
        .trim_end_matches(|c: char| matches!(c, '.' | '!' | '?' | ','))
        .trim()
        .to_ascii_uppercase();

    match normalized_word.as_str() {
        "YES" => Some(EmailReplyAction::Yes),
        "NO" => Some(EmailReplyAction::No),
        "SPAM" => Some(EmailReplyAction::Spam),
        _ => Some(EmailReplyAction::Message(trimmed.to_string())),
    }
}

fn extract_header_value(headers: &str, name: &str) -> Option<String> {
    let target = format!("{}:", name.to_ascii_lowercase());
    let mut collected = String::new();
    let mut capturing = false;

    for line in headers.replace("\r\n", "\n").lines() {
        if capturing {
            if line.starts_with(' ') || line.starts_with('\t') {
                collected.push(' ');
                collected.push_str(line.trim());
                continue;
            } else {
                break;
            }
        }
        if line.to_ascii_lowercase().starts_with(&target) {
            capturing = true;
            collected.push_str(line[target.len()..].trim());
        }
    }

    if collected.is_empty() {
        None
    } else {
        Some(collected)
    }
}

/// Spawns a lightweight `tokio` background poller that checks the configured Gmail/IMAP
/// inbox every `imap_poll_seconds` for owner replies sent to `+req_<token>` addresses.
pub fn spawn_imap_reply_poller(pool: PgPool, config: AppConfig) {
    let Some(host) = config.imap_host.clone() else {
        return;
    };
    let Some(username) = config.smtp_username.clone() else {
        return;
    };
    let Some(password) = config.smtp_password.clone() else {
        return;
    };

    let poll_secs = config.imap_poll_seconds.max(10);
    tracing::info!(
        imap_host = %host,
        imap_port = config.imap_port,
        poll_secs,
        "Starting IMAP reply-by-email poller"
    );

    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(poll_secs));
        loop {
            interval.tick().await;
            if let Err(err) = poll_once(&pool, &config, &host, config.imap_port, &username, &password).await {
                tracing::warn!(error = %err, "IMAP poll cycle failed");
            }
        }
    });
}

async fn read_until_tag<R: AsyncBufReadExt + Unpin>(
    reader: &mut R,
    tag: &str,
) -> anyhow::Result<String> {
    let mut out = String::new();
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line).await?;
        if n == 0 {
            anyhow::bail!("IMAP server closed connection unexpectedly");
        }
        out.push_str(&line);
        if line.starts_with(&format!("{tag} ")) {
            if line.starts_with(&format!("{tag} NO")) || line.starts_with(&format!("{tag} BAD")) {
                anyhow::bail!("IMAP command {tag} failed: {}", line.trim());
            }
            return Ok(out);
        }
    }
}

async fn poll_once(
    pool: &PgPool,
    config: &AppConfig,
    host: &str,
    port: u16,
    username: &str,
    password: &str,
) -> anyhow::Result<()> {
    let mut root_store = RootCertStore::empty();
    root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    let tls_config = ClientConfig::builder()
        .with_root_certificates(root_store)
        .with_no_client_auth();
    let connector = TlsConnector::from(Arc::new(tls_config));

    let tcp = TcpStream::connect((host, port)).await?;
    let server_name = ServerName::try_from(host.to_string())?;
    let tls = connector.connect(server_name, tcp).await?;

    let (read_half, mut write_half) = tokio::io::split(tls);
    let mut reader = BufReader::new(read_half);

    // Read greeting
    let mut greeting = String::new();
    reader.read_line(&mut greeting).await?;

    let escaped_pass = password.replace('\\', "\\\\").replace('"', "\\\"");
    write_half
        .write_all(format!("A1 LOGIN \"{username}\" \"{escaped_pass}\"\r\n").as_bytes())
        .await?;
    read_until_tag(&mut reader, "A1").await?;

    write_half.write_all(b"A2 SELECT INBOX\r\n").await?;
    read_until_tag(&mut reader, "A2").await?;

    write_half.write_all(b"A3 SEARCH UNSEEN\r\n").await?;
    let search_resp = read_until_tag(&mut reader, "A3").await?;

    let mut seq_ids: Vec<String> = Vec::new();
    for line in search_resp.lines() {
        if let Some(rest) = line.strip_prefix("* SEARCH") {
            for tok in rest.split_whitespace() {
                if tok.chars().all(|c| c.is_ascii_digit()) {
                    seq_ids.push(tok.to_string());
                }
            }
        }
    }

    for (i, seq) in seq_ids.iter().enumerate() {
        let fetch_tag = format!("F{i}");
        write_half
            .write_all(
                format!(
                    "{fetch_tag} FETCH {seq} (BODY.PEEK[HEADER.FIELDS (FROM TO DELIVERED-TO)] BODY.PEEK[TEXT])\r\n"
                )
                .as_bytes(),
            )
            .await?;

        // Read until tagged completion; handle literal byte blocks naturally via line reading
        let raw_msg = read_until_tag(&mut reader, &fetch_tag).await?;
        let Some(token) = extract_reply_token(&raw_msg) else {
            continue;
        };

        let Some(target) = database::find_request_by_reply_token(pool, &token).await? else {
            // Mark unknown/stale token message seen so we don't re-process endlessly
            let store_tag = format!("S{i}");
            write_half
                .write_all(format!("{store_tag} STORE {seq} +FLAGS (\\Seen)\r\n").as_bytes())
                .await?;
            let _ = read_until_tag(&mut reader, &store_tag).await;
            continue;
        };

        let from_addr = extract_header_value(&raw_msg, "From")
            .and_then(|v| extract_email_address(&v));

        let expected_owner = target
            .contact_email
            .as_deref()
            .map(str::trim)
            .filter(|s| s.contains('@'))
            .or(config.smtp_fallback_to.as_deref())
            .map(|s| s.to_ascii_lowercase());

        let authorized = match (from_addr.as_deref(), expected_owner.as_deref()) {
            (Some(from), Some(expected)) => from == expected,
            _ => false,
        };

        if !authorized {
            tracing::warn!(
                request_id = %target.request_id,
                from = ?from_addr,
                expected = ?expected_owner,
                "Rejected email reply: sender does not match business owner email"
            );
            continue;
        }

        // Extract body after the header section
        let body_slice = raw_msg
            .split("BODY[TEXT]")
            .nth(1)
            .unwrap_or(&raw_msg);
        let cleaned = strip_quoted_reply(body_slice);
        if let Some(action) = parse_reply_action(&cleaned) {
            database::apply_email_reply(pool, target.request_id, target.business_id, action).await?;
            tracing::info!(request_id = %target.request_id, "Applied owner email reply");
        }

        let store_tag = format!("S{i}");
        write_half
            .write_all(format!("{store_tag} STORE {seq} +FLAGS (\\Seen)\r\n").as_bytes())
            .await?;
        let _ = read_until_tag(&mut reader, &store_tag).await;
    }

    let _ = write_half.write_all(b"A9 LOGOUT\r\n").await;
    let _ = write_half.shutdown().await;
    // Consume any remaining bytes cleanly
    let mut _drain = [0u8; 64];
    let _ = reader.read(&mut _drain).await;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_plus_reply_token_from_headers() {
        let hdr = "To: Agecon <team+req_8f9a1b2c3d4e5f60718293a4b5c6d7e8@gmail.com>\r\nFrom: owner@clinic.com\r\n";
        assert_eq!(
            extract_reply_token(hdr).as_deref(),
            Some("req_8f9a1b2c3d4e5f60718293a4b5c6d7e8")
        );
        assert_eq!(extract_reply_token("To: normal@gmail.com"), None);
    }

    #[test]
    fn extracts_and_lowercases_sender_email() {
        assert_eq!(
            extract_email_address("Dr. Maya <Maya@NorthsideDental.com>").as_deref(),
            Some("maya@northsidedental.com")
        );
        assert_eq!(
            extract_email_address("owner@example.com").as_deref(),
            Some("owner@example.com")
        );
    }

    #[test]
    fn strips_quoted_thread_and_parses_shortcuts() {
        let raw = "YES\r\n\r\nOn Thu, Dec 4, 2026 at 10:15 AM Agecon <bot+req_123@gmail.com> wrote:\r\n> You have a new enquiry...";
        let cleaned = strip_quoted_reply(raw);
        assert_eq!(cleaned, "YES");
        assert_eq!(parse_reply_action(&cleaned), Some(EmailReplyAction::Yes));

        let spam_raw = "spam.\n> quoted";
        assert_eq!(
            parse_reply_action(&strip_quoted_reply(spam_raw)),
            Some(EmailReplyAction::Spam)
        );

        let custom = "We have slots open Friday at 2pm for $120.\n\n--\nSent from iPhone";
        assert_eq!(
            parse_reply_action(&strip_quoted_reply(custom)),
            Some(EmailReplyAction::Message(
                "We have slots open Friday at 2pm for $120.".to_string()
            ))
        );
    }
}
