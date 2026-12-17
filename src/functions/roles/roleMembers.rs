use crate::context::{DiscordContext, FnOutput};
use serenity::model::id::{GuildId, RoleId, UserId};

/// ZroleMembers{roleID?}
/// Returns a space-separated list of member IDs that have the given role.
/// Defaults to the author's highest role when no roleID is given.
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let gid: u64 = match ctx.guild_id.parse() {
        Ok(id) => id,
        Err(_) => return FnOutput::error("roleMembers", crate::error_messages::not_in_guild()),
    };
    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("roleMembers", "no HTTP client available"),
    };

    let role_id_str = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => String::new(),
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            // Resolve roleID — default to author's highest role
            let rid: u64 = if role_id_str.is_empty() {
                let author_uid: u64 = ctx
                    .author_id
                    .parse()
                    .map_err(|_| "invalid author ID".to_string())?;
                let roles = crate::ids::new::<GuildId>(gid)
                    .roles(&http)
                    .await
                    .map_err(|e| e.to_string())?;
                let member = crate::ids::new::<GuildId>(gid)
                    .member(&http, crate::ids::new::<UserId>(author_uid))
                    .await
                    .map_err(|_| "author not found".to_string())?;
                member
                    .roles
                    .iter()
                    .filter_map(|rid| roles.get(rid))
                    .max_by_key(|r| r.position)
                    .map(|r| r.id.get())
                    .ok_or_else(|| "author has no roles".to_string())?
            } else {
                role_id_str
                    .parse::<u64>()
                    .map_err(|_| format!("invalid role ID: '{}'", role_id_str))?
            };

            let mut members = Vec::new();
            let mut last_id = None::<u64>;
            loop {
                let batch = crate::ids::new::<GuildId>(gid)
                    .members(&http, Some(1000), last_id.map(crate::ids::new::<UserId>))
                    .await
                    .map_err(|e| format!("failed to fetch members: {}", e))?;
                if batch.is_empty() {
                    break;
                }
                last_id = Some(batch.last().unwrap().user.id.get());
                for m in &batch {
                    if m.roles.contains(&crate::ids::new::<RoleId>(rid)) {
                        members.push(m.user.id.to_string());
                    }
                }
                if batch.len() < 1000 {
                    break;
                }
            }
            Ok::<Vec<String>, String>(members)
        })
    });

    match result {
        Ok(ids) => FnOutput::Text(ids.join(" ")),
        Err(e) => FnOutput::error("roleMembers", e),
    }
}
