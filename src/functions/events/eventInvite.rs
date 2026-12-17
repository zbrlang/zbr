use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let eid_str = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    if eid_str.is_empty() {
        return FnOutput::error("eventInvite", crate::error_messages::required(1, "eventID"));
    }
    if eid_str.parse::<u64>().is_err() {
        return FnOutput::error(
            "eventInvite",
            crate::error_messages::expected_snowflake(1, "eventID", &eid_str),
        );
    }
    if ctx.guild_id.is_empty() {
        return FnOutput::error("eventInvite", crate::error_messages::not_in_guild());
    }

    FnOutput::Text(format!(
        "https://discord.com/events/{}/{}",
        ctx.guild_id, eid_str
    ))
}
