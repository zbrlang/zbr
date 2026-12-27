use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let g = maybe(args, 0);
    let guild = if g.trim() == "@me" {
        "@me".to_string()
    } else {
        snowflake(args, 0, "guildID")?.to_string()
    };
    let c = snowflake(args, 1, "channelID")?;
    let m = snowflake(args, 2, "messageID")?;
    Ok(format!(
        "https://discord.com/channels/{}/{}/{}",
        guild, c, m
    ))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("jumpLink", message),
    }
}
