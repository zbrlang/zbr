use crate::context::DiscordContext;
use std::collections::HashMap;
use std::net::{IpAddr, ToSocketAddrs};
use url::Url;

fn is_private_or_reserved(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_documentation()
        }
        IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified() || v6.is_unique_local(),
    }
}

/// Validates a URL against SSRF blocklists — rejects requests to
/// private/reserved IPs and known dangerous hostnames.
fn validate_url(url_str: &str) -> Result<(), String> {
    let parsed = Url::parse(url_str).map_err(|_| "invalid URL".to_string())?;

    let host = parsed.host().ok_or("URL has no host")?;

    match host {
        url::Host::Domain(domain) => {
            let lower = domain.to_lowercase();
            let dangerous: &[&str] = &[
                "localhost",
                "localhost.localdomain",
                "127.0.0.1",
                "::1",
                "0.0.0.0",
                "metadata",
                "metadata.google.internal",
                "metadata.google.internal.",
            ];
            if dangerous.contains(&lower.as_str()) {
                return Err("requests to this host are not allowed".to_string());
            }

            // Resolve hostname and check whether it points to a private/reserved IP
            if let Ok(addrs) = format!("{}:0", lower).to_socket_addrs() {
                for addr in addrs {
                    if is_private_or_reserved(&addr.ip()) {
                        return Err(
                            "requests to private or reserved IPs are not allowed".to_string()
                        );
                    }
                }
            }
        }
        url::Host::Ipv4(ip) => {
            if is_private_or_reserved(&IpAddr::V4(ip)) {
                return Err("requests to private or reserved IPs are not allowed".to_string());
            }
        }
        url::Host::Ipv6(ip) => {
            if is_private_or_reserved(&IpAddr::V6(ip)) {
                return Err("requests to private or reserved IPs are not allowed".to_string());
            }
        }
    }

    Ok(())
}

/// Executes an HTTP request and stores the status + body in context.
/// Returns (status, body) or an error string.
pub fn do_request(
    method: &str,
    url: &str,
    body: Option<&str>,
    ctx: &DiscordContext,
) -> Result<(u16, String), String> {
    // Validate URL against SSRF blocklist
    validate_url(url)?;

    // Snapshot headers before entering block_in_place
    let mut headers: HashMap<String, String> = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async { ctx.http_headers.lock().await.clone() })
    });

    let (query, form, timeout_secs, retries) = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            let mut vars = ctx.temp_vars.lock().await;
            (
                vars.remove("__http_query"),
                vars.remove("__http_form"),
                vars.get("__http_timeout").and_then(|v| v.parse::<u64>().ok()),
                vars.get("__http_retry")
                    .and_then(|v| v.parse::<u32>().ok())
                    .unwrap_or(0),
            )
        })
    });

    let method = method.to_uppercase();
    let url = match (query, Url::parse(url)) {
        (Some(q), Ok(mut parsed)) => {
            let existing = parsed.query().unwrap_or("").to_string();
            let joined = if existing.is_empty() {
                q
            } else {
                format!("{}&{}", existing, q)
            };
            parsed.set_query(Some(&joined));
            parsed.to_string()
        }
        _ => url.to_string(),
    };
    let body = match (body, form) {
        (Some(b), _) if !b.is_empty() => Some(b.to_string()),
        (_, Some(f)) => {
            headers
                .entry("Content-Type".to_string())
                .or_insert_with(|| "application/x-www-form-urlencoded".to_string());
            Some(f)
        }
        (b, None) => b.map(|s| s.to_string()),
    };
    let started = std::time::Instant::now();

    // Auto-detect Content-Type for JSON-like bodies
    let has_content_type = headers.keys().any(|k| k.to_lowercase() == "content-type");
    if !has_content_type {
        if let Some(ref b) = body {
            let trimmed = b.trim_start();
            if trimmed.starts_with('{') || trimmed.starts_with('[') {
                headers.insert("Content-Type".to_string(), "application/json".to_string());
            }
        }
    }

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            let mut builder = reqwest::Client::builder();
            if let Some(secs) = timeout_secs {
                builder = builder.timeout(std::time::Duration::from_secs(secs));
            }
            let client = builder
                .build()
                .map_err(|e| format!("request failed: {}", e))?;

            let mut req = match method.as_str() {
                "GET" => client.get(&url),
                "POST" => client.post(&url),
                "PUT" => client.put(&url),
                "DELETE" => client.delete(&url),
                "PATCH" => client.patch(&url),
                "HEAD" => client.head(&url),
                "OPTIONS" => client.request(reqwest::Method::OPTIONS, &url),
                other => return Err(format!("unsupported method: {}", other)),
            };

            for (k, v) in &headers {
                req = req.header(k.as_str(), v.as_str());
            }

            if let Some(b) = body {
                req = req.body(b);
            }

            let mut attempt = 0u32;
            let resp = loop {
                let attempt_req = match req.try_clone() {
                    Some(r) => r,
                    None => return Err("request failed: body cannot be sent again".to_string()),
                };
                match attempt_req.send().await {
                    Ok(r) if r.status().is_server_error() && attempt < retries => {}
                    Ok(r) => break r,
                    Err(_) if attempt < retries => {}
                    Err(e) => return Err(format!("request failed: {}", e)),
                }
                attempt += 1;
                tokio::time::sleep(std::time::Duration::from_millis(400 * attempt as u64)).await;
            };
            let status = resp.status().as_u16();
            let header_text = resp
                .headers()
                .iter()
                .map(|(k, v)| format!("{}: {}", k, v.to_str().unwrap_or("")))
                .collect::<Vec<String>>()
                .join("\n");
            let text = resp
                .text()
                .await
                .map_err(|e| format!("failed to read response body: {}", e))?;
            Ok((status, text, header_text))
        })
    });

    match result {
        Ok((status, body, header_text)) => {
            let latency = started.elapsed().as_millis().to_string();
            tokio::task::block_in_place(|| {
                tokio::runtime::Handle::current().block_on(async {
                    *ctx.http_last_status.lock().await = status;
                    *ctx.http_last_body.lock().await = body.clone();
                    let mut vars = ctx.temp_vars.lock().await;
                    vars.insert("__http_headers".to_string(), header_text);
                    vars.insert("__http_latency".to_string(), latency);
                })
            });
            Ok((status, body))
        }
        Err(e) => Err(e),
    }
}
