use crate::context::{DiscordContext, FnOutput};
use serenity::builder::EditScheduledEvent;
use serenity::model::guild::ScheduledEventStatus;
use serenity::model::id::{GuildId, ScheduledEventId};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let eid_str = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            return FnOutput::error(
                "eventUpdateStatus",
                crate::error_messages::required(1, "eventID"),
            )
        }
    };
    let status_str = match args.get(1) {
        Some(s) if !s.is_empty() => s.to_lowercase(),
        _ => {
            return FnOutput::error(
                "eventUpdateStatus",
                crate::error_messages::required(2, "status"),
            )
        }
    };

    let eid: u64 = match eid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "eventUpdateStatus",
                crate::error_messages::expected_snowflake(1, "eventID", &eid_str),
            )
        }
    };
    let status = match status_str.as_str() {
        "2" | "active" => ScheduledEventStatus::Active,
        "3" | "completed" => ScheduledEventStatus::Completed,
        "4" | "canceled" | "cancelled" => ScheduledEventStatus::Canceled,
        "1" | "scheduled" => {
            return FnOutput::error(
                "eventUpdateStatus",
                "an event cannot be set back to scheduled",
            );
        }
        _ => {
            return FnOutput::error(
                "eventUpdateStatus",
                crate::error_messages::expected_choice(
                    2,
                    "status",
                    "active, completed, canceled",
                    &status_str,
                ),
            )
        }
    };

    let gid: u64 = match ctx.guild_id.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error("eventUpdateStatus", crate::error_messages::not_in_guild())
        }
    };
    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("eventUpdateStatus", "no HTTP client available"),
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            crate::ids::new::<GuildId>(gid)
                .edit_scheduled_event(
                    &http,
                    crate::ids::new::<ScheduledEventId>(eid),
                    EditScheduledEvent::new().status(status),
                )
                .await
                .map_err(|e| e.to_string())
        })
    });

    match result {
        Ok(_) => FnOutput::Empty,
        Err(e) => FnOutput::error(
            "eventUpdateStatus",
            crate::error_messages::action_failed_reason("update event status", &e),
        ),
    }
}
