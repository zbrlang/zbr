use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    let entitlementID = snowflake(args, 0, "entitlementID")?;
    crate::functions::monetization::helpers::call(
        ctx,
        "POST",
        &format!("/applications/@me/entitlements/{}/consume", entitlementID),
        vec![],
        None,
    )?;
    Ok(String::new())
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("consumeEntitlement", message),
    }
}
