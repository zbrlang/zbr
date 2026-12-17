use crate::context::{DiscordContext, FnOutput};
use serenity::builder::{CreateAttachment, EditScheduledEvent};
use serenity::model::id::{GuildId, ScheduledEventId};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let eid_str = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    if eid_str.is_empty() {
        return FnOutput::error("eventCover", crate::error_messages::required(1, "eventID"));
    }
    let eid: u64 = match eid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "eventCover",
                crate::error_messages::expected_snowflake(1, "eventID", &eid_str),
            )
        }
    };
    let new_url = args.get(1).filter(|s| !s.is_empty()).cloned();
    if let Some(url) = &new_url {
        if let Err(e) = crate::functions::embeds::helpers::validate_url(url, "eventCover") {
            return e;
        }
    }

    let gid: u64 = match ctx.guild_id.parse() {
        Ok(id) => id,
        Err(_) => return FnOutput::error("eventCover", crate::error_messages::not_in_guild()),
    };
    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("eventCover", "no HTTP client available"),
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            let guild = crate::ids::new::<GuildId>(gid);
            let event_id = crate::ids::new::<ScheduledEventId>(eid);
            match new_url {
                Some(url) => {
                    let attachment = CreateAttachment::url(&http, &url)
                        .await
                        .map_err(|e| e.to_string())?;
                    guild
                        .edit_scheduled_event(
                            &http,
                            event_id,
                            EditScheduledEvent::new().image(&attachment),
                        )
                        .await
                        .map(|_| String::new())
                        .map_err(|e| e.to_string())
                }
                None => {
                    let event = guild
                        .scheduled_event(&http, event_id, false)
                        .await
                        .map_err(|e| e.to_string())?;
                    Ok(event
                        .image
                        .map(|hash| {
                            format!(
                                "https://cdn.discordapp.com/guild-events/{}/{}.png",
                                eid, hash
                            )
                        })
                        .unwrap_or_default())
                }
            }
        })
    });

    match result {
        Ok(url) if url.is_empty() => FnOutput::Empty,
        Ok(url) => FnOutput::Text(url),
        Err(e) => FnOutput::error(
            "eventCover",
            crate::error_messages::action_failed_reason("get or set event cover", &e),
        ),
    }
}
