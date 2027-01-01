use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    let skuID = snowflake(args, 0, "skuID")?;
    let body = crate::functions::monetization::helpers::call(
        ctx,
        "GET",
        "/applications/@me/skus",
        vec![],
        None,
    )?;
    let wanted = skuID.to_string();
    body.as_array()
        .and_then(|a| a.iter().find(|s| s["id"].as_str() == Some(wanted.as_str())))
        .and_then(|s| s["name"].as_str().map(|n| n.to_string()))
        .ok_or_else(|| crate::error_messages::not_found("SKU", &wanted))
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("skuName", message),
    }
}
