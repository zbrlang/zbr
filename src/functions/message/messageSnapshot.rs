use crate::context::{DiscordContext, FnOutput};
use serenity::model::id::{ChannelId, MessageId};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let mid_str = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            return FnOutput::error(
                "messageSnapshot",
                crate::error_messages::required(1, "messageID"),
            )
        }
    };
    let field_name = match args.get(1) {
        Some(s) if !s.is_empty() => s.to_lowercase(),
        _ => {
            return FnOutput::error(
                "messageSnapshot",
                crate::error_messages::required(2, "fieldName"),
            )
        }
    };
    if !["content", "attachments", "embeds", "timestamp"].contains(&field_name.as_str()) {
        return FnOutput::error(
            "messageSnapshot",
            crate::error_messages::expected_choice(
                2,
                "fieldName",
                "content, attachments, embeds, timestamp",
                &field_name,
            ),
        );
    }

    let mid: u64 = match mid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "messageSnapshot",
                crate::error_messages::expected_snowflake(1, "messageID", &mid_str),
            )
        }
    };
    let cid: u64 = match ctx.channel_id.parse() {
        Ok(id) => id,
        Err(_) => return FnOutput::error("messageSnapshot", "invalid channel ID in context"),
    };
    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => {
            return FnOutput::error(
                "messageSnapshot",
                crate::error_messages::not_available("HTTP client"),
            )
        }
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            crate::ids::new::<ChannelId>(cid)
                .message(&http, crate::ids::new::<MessageId>(mid))
                .await
        })
    });

    match result {
        Ok(msg) => match msg.message_snapshots.first() {
            Some(snapshot) => match field_name.as_str() {
                "content" => FnOutput::Text(snapshot.content.clone()),
                "timestamp" => FnOutput::Text(snapshot.timestamp.unix_timestamp().to_string()),
                "attachments" => FnOutput::Text(
                    serde_json::json!(snapshot
                        .attachments
                        .iter()
                        .map(|a| a.url.clone())
                        .collect::<Vec<_>>())
                    .to_string(),
                ),
                _ => FnOutput::Text(
                    serde_json::to_string(&snapshot.embeds).unwrap_or_else(|_| "[]".to_string()),
                ),
            },
            None => FnOutput::error(
                "messageSnapshot",
                "message does not contain a snapshot (not a forwarded message)",
            ),
        },
        Err(_) => FnOutput::error(
            "messageSnapshot",
            crate::error_messages::not_found("message", &mid_str),
        ),
    }
}
