use crate::context::{DiscordContext, FnOutput};
use crate::functions::schedule::helpers::{require_db, require_guild};

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let guild_id = match require_guild("scheduleCount", ctx) {
        Ok(g) => g,
        Err(e) => return e,
    };
    let db = match require_db("scheduleCount", ctx) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let bot_id = ctx.bot_id.clone();
    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current()
            .block_on(crate::db::count_schedules(&db, &bot_id, &guild_id))
    });
    match result {
        Ok(n) => FnOutput::Text(n.to_string()),
        Err(e) => FnOutput::error(
            "scheduleCount",
            crate::error_messages::action_failed_reason("count schedules", &e.to_string()),
        ),
    }
}
