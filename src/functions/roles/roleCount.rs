use crate::context::{DiscordContext, FnOutput};
use serenity::model::id::GuildId;

pub fn run(_args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let gid: u64 = match ctx.guild_id.parse() {
        Ok(id) => id,
        Err(_) => return FnOutput::error("roleCount", crate::error_messages::not_in_guild()),
    };

    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("roleCount", "no HTTP client available"),
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current()
            .block_on(async move { crate::ids::new::<GuildId>(gid).roles(&http).await })
    });

    match result {
        Ok(roles) => FnOutput::Text(roles.len().to_string()),
        Err(_) => FnOutput::error(
            "roleCount",
            crate::error_messages::action_failed("fetch roles"),
        ),
    }
}
