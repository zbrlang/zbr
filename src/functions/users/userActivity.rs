use crate::context::{DiscordContext, FnOutput};
use serenity::model::gateway::ActivityType;
use serenity::model::id::{GuildId, UserId};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let user_id_str = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => ctx.author_id.clone(),
    };
    let field = args
        .get(1)
        .filter(|s| !s.is_empty())
        .map(|s| s.to_lowercase())
        .unwrap_or_else(|| "name".to_string());
    if !["name", "type", "details", "state", "url"].contains(&field.as_str()) {
        return FnOutput::error(
            "userActivity",
            crate::error_messages::expected_choice(
                2,
                "field",
                "name, type, details, state, url",
                &field,
            ),
        );
    }

    let user_id = match user_id_str.parse::<u64>() {
        Ok(id) => crate::ids::new::<UserId>(id),
        Err(_) => {
            return FnOutput::error(
                "userActivity",
                crate::error_messages::expected_snowflake(1, "userID", &user_id_str),
            )
        }
    };
    let guild_id = match ctx.guild_id.parse::<u64>() {
        Ok(id) => crate::ids::new::<GuildId>(id),
        Err(_) => return FnOutput::error("userActivity", crate::error_messages::not_in_guild()),
    };

    let activity = ctx.cache.guild(guild_id).and_then(|g| {
        g.presences.get(&user_id).and_then(|p| {
            p.activities
                .iter()
                .find(|a| a.kind != ActivityType::Custom)
                .cloned()
        })
    });

    match activity {
        None => FnOutput::Text(String::new()),
        Some(a) => FnOutput::Text(match field.as_str() {
            "name" => a.name,
            "type" => match a.kind {
                ActivityType::Playing => "playing",
                ActivityType::Streaming => "streaming",
                ActivityType::Listening => "listening",
                ActivityType::Watching => "watching",
                ActivityType::Competing => "competing",
                _ => "unknown",
            }
            .to_string(),
            "details" => a.details.unwrap_or_default(),
            "state" => a.state.unwrap_or_default(),
            _ => a.url.map(|u| u.to_string()).unwrap_or_default(),
        }),
    }
}
