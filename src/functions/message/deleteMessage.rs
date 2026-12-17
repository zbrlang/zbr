use crate::context::{DiscordContext, FnOutput};
use serenity::model::id::{ChannelId, MessageId};

/// ZdeleteMessage{channelID;messageID}
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let cid_str = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            return FnOutput::error(
                "deleteMessage",
                crate::error_messages::required(1, "channelID"),
            )
        }
    };
    let mid_str = match args.get(1) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            return FnOutput::error(
                "deleteMessage",
                crate::error_messages::required(2, "messageID"),
            )
        }
    };

    let cid: u64 = match cid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "deleteMessage",
                crate::error_messages::expected_snowflake(1, "channelID", &cid_str),
            )
        }
    };
    let mid: u64 = match mid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "deleteMessage",
                crate::error_messages::expected_snowflake(2, "messageID", &mid_str),
            )
        }
    };

    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("deleteMessage", "no HTTP client available"),
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            crate::ids::new::<ChannelId>(cid)
                .delete_message(&http, crate::ids::new::<MessageId>(mid))
                .await
        })
    });

    match result {
        Ok(_) => FnOutput::Empty,
        Err(_) => FnOutput::error(
            "deleteMessage",
            crate::error_messages::action_failed("delete message"),
        ),
    }
}
