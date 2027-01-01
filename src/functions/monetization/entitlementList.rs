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
