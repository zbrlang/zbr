use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let user_id = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| ctx.author_id.clone());
    if user_id.parse::<u64>().is_err() {
        return FnOutput::error(
            "hasEntitlement",
            crate::error_messages::expected_snowflake(1, "userID", &user_id),
        );
    }
    let sku = args.get(1).filter(|s| !s.is_empty()).cloned();
    if let Some(sku) = &sku {
        if sku.parse::<u64>().is_err() {
            return FnOutput::error(
                "hasEntitlement",
                crate::error_messages::expected_snowflake(2, "skuID", sku),
            );
        }
    }
    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => {
            return FnOutput::error(
                "hasEntitlement",
                crate::error_messages::not_available("HTTP client"),
            )
        }
    };
    let token = http.token().to_string();

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            let mut query = vec![("user_id", user_id), ("exclude_ended", "true".to_string())];
            if let Some(sku) = sku {
                query.push(("sku_ids", sku));
            }
            let response = reqwest::Client::new()
                .get("https://discord.com/api/v10/applications/@me/entitlements")
                .header("Authorization", &token)
                .query(&query)
                .send()
                .await
                .map_err(|e| format!("HTTP error: {}", e))?;
            if !response.status().is_success() {
                return Err(format!("Discord answered {}", response.status()));
            }
            let body: serde_json::Value = response
                .json()
                .await
                .map_err(|e| format!("response error: {}", e))?;
            Ok(body.as_array().map_or(false, |a| !a.is_empty()))
        })
    });

    match result {
        Ok(found) => FnOutput::Text(found.to_string()),
        Err(e) => FnOutput::error(
            "hasEntitlement",
            crate::error_messages::action_failed_reason("check entitlements", &e),
        ),
    }
}
