use crate::context::{DiscordContext, FnOutput};
use crate::functions::schedule::helpers::{require_db, require_guild, require_name};

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = match require_name("scheduleInfo", &args) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let guild_id = match require_guild("scheduleInfo", ctx) {
        Ok(g) => g,
        Err(e) => return e,
    };
    let db = match require_db("scheduleInfo", ctx) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let bot_id = ctx.bot_id.clone();
    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current()
            .block_on(crate::db::get_schedule(&db, &bot_id, &guild_id, &name))
    });
    match result {
        Ok(Some(s)) => FnOutput::Text(
            serde_json::json!({
                "name": s.name,
                "kind": s.kind,
                "spec": s.spec,
                "channelID": s.channel_id,
                "timezone": s.timezone,
                "nextRun": s.next_run,
                "paused": s.paused,
                "data": s.data,
            })
            .to_string(),
        ),
        Ok(None) => FnOutput::error(
            "scheduleInfo",
            crate::error_messages::not_found("schedule", &name),
        ),
        Err(e) => FnOutput::error(
            "scheduleInfo",
            crate::error_messages::action_failed_reason("read schedule", &e.to_string()),
        ),
    }
}
