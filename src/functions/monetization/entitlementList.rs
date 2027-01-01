use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    let user = match args
        .get(0)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
    {
        Some(_) => snowflake(args, 0, "userID")?.to_string(),
        None => ctx.author_id.clone(),
    };
    let body = crate::functions::monetization::helpers::call(
        ctx,
        "GET",
        "/applications/@me/entitlements",
        vec![("user_id", user), ("exclude_ended", "true".to_string())],
        None,
    )?;
    let list: Vec<serde_json::Value> = body
        .as_array()
        .map(|a| {
            a.iter()
                .map(|e| {
                    serde_json::json!({
                        "id": e["id"],
                        "skuID": e["sku_id"],
                        "userID": e["user_id"],
                        "type": e["type"],
                        "startsAt": e["starts_at"],
                        "endsAt": e["ends_at"],
                        "consumed": e["consumed"].as_bool().unwrap_or(false),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(serde_json::Value::Array(list).to_string())
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("entitlementList", message),
    }
}
