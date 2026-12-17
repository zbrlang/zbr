use crate::context::{DiscordContext, FnOutput};
use serenity::model::id::ChannelId;

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let cid_str = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| ctx.channel_id.clone());
    let cid: u64 = match cid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "lastMessageID",
                crate::error_messages::expected_snowflake(1, "channel ID", &cid_str),
            )
        }
    };

    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => {
            return FnOutput::error(
                "lastMessageID",
                crate::error_messages::requires_set_first("HTTP client"),
            )
        }
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current()
            .block_on(async move { crate::ids::new::<ChannelId>(cid).to_channel(&http).await })
    });

    match result {
        Ok(channel) => {
            if let Some(guild_channel) = channel.clone().guild() {
                match guild_channel.last_message_id {
                    Some(id) => FnOutput::Text(id.to_string()),
                    None => FnOutput::Text("".to_string()),
                }
            } else if let Some(private) = channel.private() {
                match private.last_message_id {
                    Some(id) => FnOutput::Text(id.to_string()),
                    None => FnOutput::Text("".to_string()),
                }
            } else {
                FnOutput::Text("".to_string())
            }
        }
        Err(_) => FnOutput::error(
            "lastMessageID",
            crate::error_messages::not_found("channel", &cid_str),
        ),
    }
}
