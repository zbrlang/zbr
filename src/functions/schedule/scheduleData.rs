use super::helpers::{require_db, require_guild, require_name};
use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    if args.get(0).map_or(true, |s| s.is_empty()) {
        return FnOutput::Text(ctx.options.get("data").cloned().unwrap_or_default());
    }

    let name = match require_name("scheduleData", &args) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let guild_id = match require_guild("scheduleData", ctx) {
        Ok(g) => g,
        Err(e) => return e,
    };
    let db = match require_db("scheduleData", ctx) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let bot_id = ctx.bot_id.clone();

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current()
            .block_on(async { crate::db::get_schedule(&db, &bot_id, &guild_id, &name).await })
    });

    match result {
        Ok(Some(schedule)) => FnOutput::Text(schedule.data),
        Ok(None) => FnOutput::error(
            "scheduleData",
            crate::error_messages::not_found("schedule", &name),
        ),
        Err(e) => FnOutput::error(
            "scheduleData",
            crate::error_messages::action_failed_reason("read schedule", &e.to_string()),
        ),
    }
}
