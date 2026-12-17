use crate::context::{DiscordContext, FnOutput};
use serenity::model::id::{ChannelId, MessageId};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let mid_str = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            return FnOutput::error(
                "pollExpiration",
                crate::error_messages::required(1, "pollID"),
            )
        }
    };
    let mid: u64 = match mid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "pollExpiration",
                crate::error_messages::expected_snowflake(1, "pollID", &mid_str),
            )
        }
    };
    let cid_str = args
        .get(1)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| ctx.channel_id.clone());
    let cid: u64 = match cid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "pollExpiration",
                crate::error_messages::expected_snowflake(2, "channelID", &cid_str),
            )
        }
    };
    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("pollExpiration", "no HTTP client available"),
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            crate::ids::new::<ChannelId>(cid)
                .message(&http, crate::ids::new::<MessageId>(mid))
                .await
        })
    });

    match result {
        Ok(msg) => match msg.poll {
            Some(poll) => FnOutput::Text(
                poll.expiry
                    .map(|t| t.unix_timestamp().to_string())
                    .unwrap_or_default(),
            ),
            None => FnOutput::error("pollExpiration", "message has no poll"),
        },
        Err(_) => FnOutput::error(
            "pollExpiration",
            crate::error_messages::not_found("message", &mid_str),
        ),
    }
}
