use crate::context::{DiscordContext, FnOutput};
use serenity::model::id::{GuildId, UserId};

/// ZgetBanReason{userID;guildID?}
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let uid_str = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => return FnOutput::error("getBanReason", crate::error_messages::required(1, "userID")),
    };

    let uid: u64 = match uid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "getBanReason",
                crate::error_messages::expected_snowflake(1, "userID", &uid_str),
            )
        }
    };

    let gid_str = match args.get(1) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => ctx.guild_id.clone(),
    };

    let gid: u64 = match gid_str.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error(
                "getBanReason",
                crate::error_messages::expected_snowflake(2, "guildID", &gid_str),
            )
        }
    };

    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("getBanReason", "no HTTP client available"),
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            crate::ids::new::<GuildId>(gid)
                .get_ban(&http, crate::ids::new::<UserId>(uid))
                .await
        })
    });

    match result {
        Ok(Some(ban)) => FnOutput::Text(ban.reason.unwrap_or_default()),
        // Not banned or no reason set
        Ok(None) | Err(_) => FnOutput::Text(String::new()),
    }
}
