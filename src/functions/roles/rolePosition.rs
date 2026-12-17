use crate::context::{DiscordContext, FnOutput};
use serenity::model::id::{GuildId, RoleId, UserId};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let role_id_str = if args.get(0).map(|s| s.is_empty()).unwrap_or(true) {
        // fetch author's top role
        let http = match ctx.http.as_ref() {
            Some(h) => h.clone(),
            None => return FnOutput::error("rolePosition", "no HTTP client available"),
        };
        let guild_id = match ctx.guild_id.parse::<u64>() {
            Ok(id) => crate::ids::new::<GuildId>(id),
            Err(_) => {
                return FnOutput::error("rolePosition", crate::error_messages::not_in_guild())
            }
        };
        let user_id = match ctx.author_id.parse::<u64>() {
            Ok(id) => crate::ids::new::<UserId>(id),
            Err(_) => {
                return FnOutput::error(
                    "rolePosition",
                    crate::error_messages::expected_snowflake(1, "user ID", &ctx.author_id),
                )
            }
        };
        let member = tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current()
                .block_on(async move { http.get_member(guild_id, user_id).await })
        });
        match member {
            Ok(m) => m.roles.first().map(|r| r.to_string()).unwrap_or_default(),
            Err(_) => {
                return FnOutput::error(
                    "rolePosition",
                    crate::error_messages::action_failed("get author's top role"),
                )
            }
        }
    } else {
        args[0].clone()
    };

    let rid: u64 = match role_id_str.parse() {
        Ok(id) => id,
        Err(_) => return FnOutput::error("rolePosition", "invalid role ID"),
    };

    let gid: u64 = match ctx.guild_id.parse() {
        Ok(id) => id,
        Err(_) => return FnOutput::error("rolePosition", crate::error_messages::not_in_guild()),
    };

    let http = match &ctx.http {
        Some(h) => h.clone(),
        None => return FnOutput::error("rolePosition", "no HTTP client available"),
    };

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            let roles = crate::ids::new::<GuildId>(gid)
                .roles(&http)
                .await
                .map_err(|e| e.to_string())?;
            if let Some(role) = roles.get(&crate::ids::new::<RoleId>(rid)) {
                Ok(role.position)
            } else {
                Err("role not found".to_string())
            }
        })
    });

    match result {
        Ok(pos) => FnOutput::Text(pos.to_string()),
        Err(e) => FnOutput::error("rolePosition", e),
    }
}
