use super::helpers::{require_db, require_guild};
use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let separator = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| ", ".to_string());
    let guild_id = match require_guild("scheduleList", ctx) {
        Ok(g) => g,
        Err(e) => return e,
    };
    let db = match require_db("scheduleList", ctx) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let bot_id = ctx.bot_id.clone();

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current()
            .block_on(async { crate::db::list_schedules(&db, &bot_id, &guild_id).await })
    });

    match result {
        Ok(schedules) => FnOutput::Text(
            schedules
                .iter()
                .map(|s| s.name.clone())
                .collect::<Vec<_>>()
                .join(&separator),
        ),
        Err(e) => FnOutput::error(
            "scheduleList",
            crate::error_messages::action_failed_reason("list schedules", &e.to_string()),
        ),
    }
}
