use super::helpers::{children, MESSAGE_CHILDREN};
use crate::context::{DiscordContext, FnOutput};
use crate::functions::embeds::helpers::validate_snowflake;
use serenity::model::id::{ChannelId, MessageId};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("editV2", "no HTTP client available"),
    };

    let channel_id_str = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    let channel_id = match validate_snowflake(&channel_id_str, "editV2", "channel ID") {
        Ok(id) => id,
        Err(e) => return e,
    };
    let message_id_str = args
        .get(1)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    let message_id = match validate_snowflake(&message_id_str, "editV2", "message ID") {
        Ok(id) => id,
        Err(e) => return e,
    };

    let components = match children("editV2", &args, 2, MESSAGE_CHILDREN) {
        Ok(c) => c,
        Err(e) => return e,
    };
    if let Err(e) = crate::v2::validate(&components) {
        return FnOutput::error("editV2", e);
    }

    let payload = crate::v2::payload(&components, false, &None, &None);
    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            crate::v2::edit_message(
                &http,
                crate::ids::new::<ChannelId>(channel_id),
                crate::ids::new::<MessageId>(message_id),
                &payload,
            )
            .await
        })
    });

    match result {
        Ok(_) => FnOutput::Empty,
        Err(e) => FnOutput::error(
            "editV2",
            crate::error_messages::action_failed_reason("edit message", &e),
        ),
    }
}
