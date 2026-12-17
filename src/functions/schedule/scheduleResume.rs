use super::helpers::{require_db, require_guild, require_name};
use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = match require_name("scheduleResume", &args) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let guild_id = match require_guild("scheduleResume", ctx) {
        Ok(g) => g,
        Err(e) => return e,
    };
    let db = match require_db("scheduleResume", ctx) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let bot_id = ctx.bot_id.clone();

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            match crate::db::get_schedule(&db, &bot_id, &guild_id, &name).await? {
                Some(schedule) => {
                    let now = chrono::Utc::now().timestamp();
                    let next_run = crate::scheduler::next_run_after(&schedule, now)
                        .unwrap_or(schedule.next_run);
                    crate::db::set_schedule_paused(&db, &bot_id, &guild_id, &name, false, next_run)
                        .await
                }
                None => Ok(false),
            }
        })
    });

    match result {
        Ok(true) => FnOutput::Empty,
        Ok(false) => FnOutput::error(
            "scheduleResume",
            crate::error_messages::not_found("schedule", &name),
        ),
        Err(e) => FnOutput::error(
            "scheduleResume",
            crate::error_messages::action_failed_reason("resume schedule", &e.to_string()),
        ),
    }
}
