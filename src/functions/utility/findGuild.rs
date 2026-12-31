use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    use serenity::model::id::GuildId;
    let q = text(args, 0, "guildIDNameInviteLink")?.trim().to_string();
    if let Ok(id) = q.parse::<u64>() {
        if id > 0 && ctx.cache.guild(GuildId::new(id)).is_some() {
            return Ok(id.to_string());
        }
    }
    let lower = q.to_lowercase();
    for id in ctx.cache.guilds() {
        if let Some(g) = ctx.cache.guild(id) {
            if g.name.to_lowercase() == lower {
                return Ok(id.to_string());
            }
        }
    }
    Ok(if flag(args, 1) {
        ctx.guild_id.clone()
    } else {
        String::new()
    })
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("findGuild", message),
    }
}
