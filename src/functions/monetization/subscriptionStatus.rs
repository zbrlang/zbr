use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    let userID = snowflake(args, 0, "userID")?;
    let mut query = vec![("user_id", userID.to_string())];
    if args.get(1).map(|s| !s.trim().is_empty()).unwrap_or(false) {
        query.push(("sku_ids", snowflake(args, 1, "skuID")?.to_string()));
    }
    let body = crate::functions::monetization::helpers::call(
        ctx,
        "GET",
        "/applications/@me/entitlements",
        query,
        None,
    )?;
    let now = chrono::Utc::now();
    let list = body.as_array().cloned().unwrap_or_default();
    let active = list.iter().any(|e| {
        !e["deleted"].as_bool().unwrap_or(false)
            && !e["consumed"].as_bool().unwrap_or(false)
            && match e["ends_at"].as_str() {
                None => true,
                Some(t) => chrono::DateTime::parse_from_rfc3339(t)
                    .map(|d| d > now)
                    .unwrap_or(false),
            }
    });
    Ok(if active {
        "active"
    } else if list.is_empty() {
        "none"
    } else {
        "expired"
    }
    .to_string())
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("subscriptionStatus", message),
    }
}
