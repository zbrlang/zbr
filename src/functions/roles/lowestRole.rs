use crate::context::{DiscordContext, FnOutput};
use serenity::model::id::{GuildId, UserId};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let uid_opt: Option<String> = match args.get(0) {
        Some(s) if !s.is_empty() => Some(s.clone()),
        _ => None,
    };
    let author_id = ctx.author_id.clone();

    let gid: u64 = match ctx.guild_id.parse() {
        Ok(id) => id,
        Err(_) => return FnOutput::error("lowestRole", crate::error_messages::not_in_guild()),
    };

    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("lowestRole", "no HTTP client available"),
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            let roles = crate::ids::new::<GuildId>(gid)
                .roles(&http)
                .await
                .map_err(|e| e.to_string())?;

            // Default to author when no userID given
            let uid_str = uid_opt.unwrap_or(author_id);
            let uid: u64 = uid_str
                .parse()
                .map_err(|_| crate::error_messages::expected_snowflake(1, "user ID", &uid_str))?;
            let member = crate::ids::new::<GuildId>(gid)
                .member(&http, crate::ids::new::<UserId>(uid))
                .await
                .map_err(|_| crate::error_messages::not_found("user", &uid_str))?;

            let lowest = member
                .roles
                .iter()
                .filter_map(|rid| roles.get(rid))
                .filter(|r| r.id.get() != gid) // Exclude @everyone
                .min_by_key(|r| r.position);
            Ok::<String, String>(lowest.map(|r| r.id.to_string()).unwrap_or_default())
        })
    });

    match result {
        Ok(id) => FnOutput::Text(id),
        Err(e) => FnOutput::error("lowestRole", e),
    }
}
