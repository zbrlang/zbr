use crate::context::{DiscordContext, FnOutput};
use crate::functions::schedule::helpers::{require_db, require_guild, require_name};

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = match require_name("scheduleRunNow", &args) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let guild_id = match require_guild("scheduleRunNow", ctx) {
        Ok(g) => g,
        Err(e) => return e,
    };
    let db = match require_db("scheduleRunNow", ctx) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let bot_id = ctx.bot_id.clone();
    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            match crate::db::get_schedule(&db, &bot_id, &guild_id, &name).await? {
                None => Ok::<Option<bool>, sqlx::Error>(None),
                Some(s) if s.paused => Ok(Some(false)),
                Some(_) => {
                    crate::db::set_schedule_next_run(
                        &db,
                        &bot_id,
                        &guild_id,
                        &name,
                        chrono::Utc::now().timestamp(),
                    )
                    .await?;
                    Ok(Some(true))
                }
            }
        })
    });
    match result {
        Ok(Some(true)) => FnOutput::Empty,
        Ok(Some(false)) => {
            FnOutput::error("scheduleRunNow", format!("schedule '{}' is paused", name))
        }
        Ok(None) => FnOutput::error(
            "scheduleRunNow",
            crate::error_messages::not_found("schedule", &name),
        ),
        Err(e) => FnOutput::error(
            "scheduleRunNow",
            crate::error_messages::action_failed_reason("update schedule", &e.to_string()),
        ),
    }
}
