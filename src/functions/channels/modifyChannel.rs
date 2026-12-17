use crate::context::{DiscordContext, FnOutput};
use serenity::builder::EditChannel;
use serenity::model::id::ChannelId;

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let cid_str = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    if cid_str.is_empty() {
        return FnOutput::error(
            "modifyChannel",
            crate::error_messages::required(1, "channel ID"),
        );
    }

    let cid: u64 = match cid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "modifyChannel",
                crate::error_messages::expected_snowflake(1, "channel ID", &cid_str),
            )
        }
    };

    let name = args
        .get(1)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| "!unchanged".to_string());
    let topic = args
        .get(2)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| "!unchanged".to_string());
    let nsfw_str = args
        .get(3)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| "!unchanged".to_string());
    let position_str = args
        .get(4)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| "!unchanged".to_string());
    let category_id_str = args
        .get(5)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| "!unchanged".to_string()); // special case: allows "" to mean clear parent

    let mut builder = EditChannel::new();

    if name != "!unchanged" {
        builder = builder.name(name);
    }
    if topic != "!unchanged" {
        builder = builder.topic(topic);
    }
    if nsfw_str != "!unchanged" {
        let nsfw = match nsfw_str.as_str() {
            "true" => true,
            "false" => false,
            _ => {
                return FnOutput::error(
                    "modifyChannel",
                    crate::error_messages::expected_boolean(4, "nsfw", &nsfw_str),
                )
            }
        };
        builder = builder.nsfw(nsfw);
    }
    if position_str != "!unchanged" {
        let pos: u16 = match position_str.parse() {
            Ok(p) => p,
            Err(_) => {
                return FnOutput::error(
                    "modifyChannel",
                    crate::error_messages::expected_integer(5, "position", &position_str),
                )
            }
        };
        builder = builder.position(pos);
    }
    if category_id_str != "!unchanged" {
        if category_id_str.is_empty() {
            builder = builder.category(None);
        } else {
            let cat_id: u64 = match category_id_str.parse() {
                Ok(id) => id,
                Err(_) => {
                    return FnOutput::error(
                        "modifyChannel",
                        crate::error_messages::expected_snowflake(
                            6,
                            "category ID",
                            &category_id_str,
                        ),
                    )
                }
            };
            builder = builder.category(Some(crate::ids::new::<ChannelId>(cat_id)));
        }
    }

    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => {
            return FnOutput::error(
                "modifyChannel",
                crate::error_messages::requires_set_first("HTTP client"),
            )
        }
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current()
            .block_on(async move { crate::ids::new::<ChannelId>(cid).edit(&http, builder).await })
    });

    match result {
        Ok(_) => FnOutput::Empty,
        Err(_) => FnOutput::error(
            "modifyChannel",
            crate::error_messages::not_found("channel", &cid_str),
        ),
    }
}
