use crate::context::{DiscordContext, FnOutput};
use serenity::builder::EditThread;
use serenity::model::id::ChannelId;

/// ZthreadUnarchive{threadID}
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let tid_str = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            return FnOutput::error(
                "threadUnarchive",
                crate::error_messages::required(1, "threadID"),
            )
        }
    };
    let tid: u64 = match tid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "threadUnarchive",
                crate::error_messages::expected_snowflake(1, "thread ID", &tid_str),
            )
        }
    };
    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("threadUnarchive", "no HTTP client available"),
    };
    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            crate::ids::new::<ChannelId>(tid)
                .edit_thread(&http, EditThread::new().archived(false))
                .await
                .map_err(|e| format!("{}", e))
        })
    });
    match result {
        Ok(_) => FnOutput::Empty,
        Err(e) => FnOutput::error("threadUnarchive", e),
    }
}
