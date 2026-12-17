use super::helpers::{parse_timezone, require_db, require_guild, require_name};
use crate::context::{DiscordContext, FnOutput};
use chrono::TimeZone;

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = match require_name("scheduleNext", &args) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let format = args.get(1).filter(|s| !s.is_empty()).cloned();
    let guild_id = match require_guild("scheduleNext", ctx) {
        Ok(g) => g,
        Err(e) => return e,
    };
    let db = match require_db("scheduleNext", ctx) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let bot_id = ctx.bot_id.clone();

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current()
            .block_on(async { crate::db::get_schedule(&db, &bot_id, &guild_id, &name).await })
    });

    match result {
        Ok(Some(schedule)) if schedule.paused => {
            FnOutput::error("scheduleNext", format!("schedule '{}' is paused", name))
        }
        Ok(Some(schedule)) => match format {
            None => FnOutput::Text(schedule.next_run.to_string()),
            Some(format) => {
                let tz = parse_timezone(&schedule.timezone);
                match tz.timestamp_opt(schedule.next_run, 0).single() {
                    Some(time) => {
                        match crate::functions::time::helpers::format_datetime(&time, &format) {
                            Some(text) => FnOutput::Text(text),
                            None => FnOutput::error(
                                "scheduleNext",
                                format!("invalid time format: '{}'", format),
                            ),
                        }
                    }
                    None => FnOutput::error("scheduleNext", "invalid timestamp"),
                }
            }
        },
        Ok(None) => FnOutput::error(
            "scheduleNext",
            crate::error_messages::not_found("schedule", &name),
        ),
        Err(e) => FnOutput::error(
            "scheduleNext",
            crate::error_messages::action_failed_reason("read schedule", &e.to_string()),
        ),
    }
}
