use super::helpers::{children, MESSAGE_CHILDREN};
use crate::context::{DiscordContext, FnOutput};
use crate::functions::embeds::helpers::{
    validate_bool, validate_channel_same_guild, validate_snowflake,
};
use serenity::model::id::ChannelId;

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => {
            return FnOutput::error(
                "sendV2",
                crate::error_messages::action_failed_reason(
                    "send message",
                    "no HTTP client available",
                ),
            )
        }
    };

    let channel_id_str = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    let channel_id = match validate_snowflake(&channel_id_str, "sendV2", "channel ID") {
        Ok(id) => id,
        Err(e) => return e,
    };
    if let Err(e) = validate_channel_same_guild(channel_id, ctx, http.clone(), "sendV2") {
        return e;
    }

    let return_id = match args.get(1).map(|s| s.as_str()) {
        None | Some("") => false,
        Some(s) => match validate_bool(s, "sendV2") {
            Ok(b) => b,
            Err(e) => return e,
        },
    };

    let components = match children("sendV2", &args, 2, MESSAGE_CHILDREN) {
        Ok(c) => c,
        Err(e) => return e,
    };
    if let Err(e) = crate::v2::validate(&components) {
        return FnOutput::error("sendV2", e);
    }

    let payload = crate::v2::payload(&components, false, &None, &None);
    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            crate::v2::send_message(&http, crate::ids::new::<ChannelId>(channel_id), &payload).await
        })
    });

    match result {
        Ok(id) if return_id => FnOutput::Text(id),
        Ok(_) => FnOutput::Empty,
        Err(e) => FnOutput::error(
            "sendV2",
            crate::error_messages::action_failed_reason("send message", &e),
        ),
    }
}
