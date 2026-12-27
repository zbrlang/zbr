use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let id = snowflake(args, 0, "id")?;
    let kind = sep(args, 1, "user").to_lowercase();
    match kind.as_str() {
        "user" => Ok(format!("<@{}>", id)),
        "role" => Ok(format!("<@&{}>", id)),
        "channel" => Ok(format!("<#{}>", id)),
        _ => Err(crate::error_messages::expected_choice(
            2,
            "type",
            "user, role, channel",
            &kind,
        )),
    }
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("mention", message),
    }
}
