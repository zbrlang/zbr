use crate::context::{DiscordContext, FnOutput};
use serenity::model::id::{ChannelId, GuildId, UserId};

/// ZvoiceMemberCount{channelID?}
/// Defaults to the author's current voice channel if no channelID is given.
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let gid: u64 = match ctx.guild_id.parse() {
        Ok(id) => id,
        Err(_) => {
            return FnOutput::error("voiceMemberCount", crate::error_messages::not_in_guild())
        }
    };

    let channel_id: u64 = match args.get(0) {
        Some(s) if !s.is_empty() => match s.parse() {
            Ok(id) => id,
            Err(_) => {
                return FnOutput::error(
                    "voiceMemberCount",
                    crate::error_messages::expected_snowflake(1, "channelID", s),
                )
            }
        },
        _ => {
            let author_uid: u64 = match ctx.author_id.parse() {
                Ok(id) => id,
                Err(_) => {
                    return FnOutput::error(
                        "voiceMemberCount",
                        crate::error_messages::expected_snowflake(1, "authorID", &ctx.author_id),
                    )
                }
            };
            match ctx
                .cache
                .guild(crate::ids::new::<GuildId>(gid))
                .and_then(|g| {
                    g.voice_states
                        .get(&crate::ids::new::<UserId>(author_uid))
                        .and_then(|vs| vs.channel_id)
                }) {
                Some(cid) => cid.get(),
                None => {
                    return FnOutput::error(
                        "voiceMemberCount",
                        crate::error_messages::required(1, "channelID"),
                    )
                }
            }
        }
    };

    let target = crate::ids::new::<ChannelId>(channel_id);

    let count = ctx
        .cache
        .guild(crate::ids::new::<GuildId>(gid))
        .map(|g| {
            g.voice_states
                .values()
                .filter(|vs| vs.channel_id == Some(target))
                .count()
        })
        .unwrap_or(0);

    FnOutput::Text(count.to_string())
}
