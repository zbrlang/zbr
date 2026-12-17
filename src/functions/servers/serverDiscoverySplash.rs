use crate::context::{DiscordContext, FnOutput};
use serenity::model::id::GuildId;

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let guild_id_str = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| ctx.guild_id.clone());
    if guild_id_str.is_empty() {
        return FnOutput::Text(String::new());
    }

    let guild_id = match guild_id_str.parse::<u64>() {
        Ok(id) => crate::ids::new::<GuildId>(id),
        Err(_) => {
            return FnOutput::error(
                "serverDiscoverySplash",
                crate::error_messages::not_found("guild", &guild_id_str),
            )
        }
    };

    let http = match ctx.http.as_ref() {
        Some(h) => h.clone(),
        None => return FnOutput::error("serverDiscoverySplash", "no HTTP client available"),
    };
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            match http.get_guild(guild_id).await {
                Ok(guild) => match guild.discovery_splash {
                    Some(hash) => FnOutput::Text(format!(
                        "https://cdn.discordapp.com/discovery-splashes/{}/{}.webp?size=4096",
                        guild.id, hash
                    )),
                    None => FnOutput::Text(String::new()),
                },
                Err(_) => FnOutput::error(
                    "serverDiscoverySplash",
                    crate::error_messages::not_found("guild", &guild_id_str),
                ),
            }
        })
    })
}
