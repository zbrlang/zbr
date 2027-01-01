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
