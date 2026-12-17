use crate::context::{DiscordContext, FnOutput};
use serenity::model::id::{ChannelId, MessageId};

/// ZgetEmbedData{channelID;messageID;embedIndex;type}
/// type: title, description, footer, color, image, timestamp
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let cid_str = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or(ctx.channel_id.clone());
    let mid_str = args
        .get(1)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    let embed_index_str = args
        .get(2)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    let data_type = args
        .get(3)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();

    if mid_str.is_empty() {
        return FnOutput::error("getEmbedData", "messageID is required");
    }

    let embed_index: usize = match embed_index_str.as_str() {
        s if !s.is_empty() => match s.parse::<usize>() {
            Ok(n) if n >= 1 => n,
            _ => {
                return FnOutput::error(
                    "getEmbedData",
                    format!("invalid embedIndex: '{}' (must be 1 or greater)", s),
                )
            }
        },
        _ => {
            return FnOutput::error(
                "getEmbedData",
                crate::error_messages::required(3, "embedIndex"),
            )
        }
    };
    if data_type.is_empty() {
        return FnOutput::error("getEmbedData", crate::error_messages::required(4, "type"));
    }

    let cid: u64 = match cid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error("getEmbedData", format!("invalid channel ID: '{}'", cid_str))
        }
    };
    let mid: u64 = match mid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error("getEmbedData", format!("invalid message ID: '{}'", mid_str))
        }
    };

    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("getEmbedData", "no HTTP client available"),
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            crate::ids::new::<ChannelId>(cid)
                .message(&http, crate::ids::new::<MessageId>(mid))
                .await
        })
    });

    match result {
        Ok(msg) => {
            let embed = match msg.embeds.get(embed_index - 1) {
                Some(e) => e,
                None => return FnOutput::Text(String::new()),
            };

            let value = match data_type.as_str() {
                "title" => embed.title.clone().unwrap_or_default(),
                "description" => embed.description.clone().unwrap_or_default(),
                "footer" => embed
                    .footer
                    .as_ref()
                    .map(|f| f.text.clone())
                    .unwrap_or_default(),
                "color" => embed
                    .colour
                    .map(|c| format!("#{:06X}", c.0))
                    .unwrap_or_default(),
                "image" => embed
                    .image
                    .as_ref()
                    .map(|i| i.url.clone())
                    .unwrap_or_default(),
                "timestamp" => embed.timestamp.map(|t| t.to_string()).unwrap_or_default(),
                other => {
                    return FnOutput::error(
                        "getEmbedData",
                        crate::error_messages::expected_choice(
                            4,
                            "type",
                            "title, description, footer, color, image, or timestamp",
                            other,
                        ),
                    )
                }
            };

            FnOutput::Text(value)
        }
        Err(_) => FnOutput::error(
            "getEmbedData",
            crate::error_messages::not_found("message", &mid_str),
        ),
    }
}
