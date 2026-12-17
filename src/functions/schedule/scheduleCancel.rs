use super::helpers::{require_db, require_guild, require_name};
use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = match require_name("scheduleCancel", &args) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let guild_id = match require_guild("scheduleCancel", ctx) {
        Ok(g) => g,
        Err(e) => return e,
    };
    let db = match require_db("scheduleCancel", ctx) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let bot_id = ctx.bot_id.clone();

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current()
            .block_on(async { crate::db::delete_schedule(&db, &bot_id, &guild_id, &name).await })
    });

    match result {
        Ok(true) => FnOutput::Empty,
        Ok(false) => FnOutput::error(
            "scheduleCancel",
            crate::error_messages::not_found("schedule", &name),
        ),
        Err(e) => FnOutput::error(
            "scheduleCancel",
            crate::error_messages::action_failed_reason("cancel schedule", &e.to_string()),
        ),
    }
}
