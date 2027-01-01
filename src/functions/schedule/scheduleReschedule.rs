use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::schedule::helpers::{
    parse_cron, parse_timezone, require_db, require_guild, require_name, MIN_INTERVAL_SECS,
};

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = match require_name("scheduleReschedule", &args) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let spec = crate::tryf!("scheduleReschedule", text(&args, 1, "spec"));
    let guild_id = match require_guild("scheduleReschedule", ctx) {
        Ok(g) => g,
        Err(e) => return e,
    };
    let db = match require_db("scheduleReschedule", ctx) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let bot_id = ctx.bot_id.clone();
    let schedule = match tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current()
            .block_on(crate::db::get_schedule(&db, &bot_id, &guild_id, &name))
    }) {
        Ok(Some(s)) => s,
        Ok(None) => {
            return FnOutput::error(
                "scheduleReschedule",
                crate::error_messages::not_found("schedule", &name),
            )
        }
        Err(e) => {
            return FnOutput::error(
                "scheduleReschedule",
                crate::error_messages::action_failed_reason("read schedule", &e.to_string()),
            )
        }
    };
    let now = chrono::Utc::now().timestamp();
    let (stored, next_run) = match schedule.kind.as_str() {
        "every" => {
            let seconds = match crate::functions::cooldown::helpers::parse_duration(&spec) {
                Ok(s) => s,
                Err(e) => return FnOutput::error("scheduleReschedule", e),
            };
            if seconds < MIN_INTERVAL_SECS {
                return FnOutput::error(
                    "scheduleReschedule",
                    format!("duration must be at least {} seconds", MIN_INTERVAL_SECS),
                );
