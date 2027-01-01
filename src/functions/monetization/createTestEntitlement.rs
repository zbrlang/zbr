use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    let skuID = snowflake(args, 0, "skuID")?;
    let ownerID = snowflake(args, 1, "ownerID")?;
    let kind = sep(args, 2, "user").to_lowercase();
    let owner_type = match kind.as_str() {
        "user" => 2,
        "server" => 1,
        _ => {
            return Err(crate::error_messages::expected_choice(
                3,
                "ownerType",
                "user, server",
                &kind,
            ))
        }
    };
    let body = crate::functions::monetization::helpers::call(
        ctx,
        "POST",
        "/applications/@me/entitlements",
        vec![],
        Some(
            serde_json::json!({"sku_id": skuID.to_string(), "owner_id": ownerID.to_string(), "owner_type": owner_type}),
        ),
    )?;
    Ok(body["id"].as_str().unwrap_or_default().to_string())
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("createTestEntitlement", message),
    }
}
