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
