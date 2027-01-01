use crate::context::DiscordContext;

pub fn call(
    ctx: &DiscordContext,
    method: &str,
    path: &str,
    query: Vec<(&str, String)>,
    body: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let http = ctx
        .http
        .clone()
        .ok_or_else(|| crate::error_messages::not_available("HTTP client"))?;
    let token = http.token().to_string();
    let method = reqwest::Method::from_bytes(method.as_bytes()).map_err(|e| e.to_string())?;
    let url = format!("https://discord.com/api/v10{}", path);

    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            let mut request = reqwest::Client::new()
                .request(method, &url)
                .header("Authorization", &token)
                .query(&query);
            if let Some(b) = body {
                request = request.json(&b);
            }
            let response = request
                .send()
                .await
                .map_err(|e| format!("HTTP error: {}", e))?;
            let status = response.status();
            let text = response
                .text()
                .await
                .map_err(|e| format!("response error: {}", e))?;
            if !status.is_success() {
                let short: String = text.chars().take(200).collect();
                return Err(format!("Discord answered {}: {}", status, short));
            }
            if text.trim().is_empty() {
                return Ok(serde_json::Value::Null);
            }
            serde_json::from_str(&text).map_err(|e| format!("response error: {}", e))
        })
    })
}
