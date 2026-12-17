use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let arg = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            return FnOutput::error(
                "onboardingSetEnabled",
                crate::error_messages::required(1, "enabled"),
            )
        }
    };
    let enabled = match arg.to_lowercase().as_str() {
        "true" => true,
        "false" => false,
        other => {
            return FnOutput::error(
                "onboardingSetEnabled",
                crate::error_messages::expected_boolean(1, "enabled", other),
            )
        }
    };
    let body = serde_json::json!({ "enabled": enabled });

    if ctx.guild_id.parse::<u64>().is_err() {
        return FnOutput::error(
            "onboardingSetEnabled",
            crate::error_messages::not_in_guild(),
        );
    }
    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => {
            return FnOutput::error(
                "onboardingSetEnabled",
                crate::error_messages::not_available("HTTP client"),
            )
        }
    };
    let token = http.token().to_string();
    let gid = ctx.guild_id.clone();

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            let response = reqwest::Client::new()
                .put(format!(
                    "https://discord.com/api/v10/guilds/{}/onboarding",
                    gid
                ))
                .header("Authorization", &token)
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("HTTP error: {}", e))?;

            if response.status().is_success() {
                Ok(())
            } else {
                let status = response.status();
                let reason = response
                    .json::<serde_json::Value>()
                    .await
                    .ok()
                    .and_then(|v| v["message"].as_str().map(|s| s.to_string()))
                    .unwrap_or_else(|| status.to_string());
                Err(reason)
            }
        })
    });

    match result {
        Ok(()) => FnOutput::Empty,
        Err(e) => FnOutput::error(
            "onboardingSetEnabled",
            crate::error_messages::action_failed_reason("update onboarding", &e),
        ),
    }
}
