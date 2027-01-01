use crate::context::{DiscordContext, FnOutput};
use sqlx::SqlitePool;
use std::sync::Arc;

pub fn database(ctx: &DiscordContext, name: &str) -> Result<Arc<SqlitePool>, FnOutput> {
    ctx.db
        .clone()
        .ok_or_else(|| FnOutput::error(name, "no database available"))
}

pub fn guild(ctx: &DiscordContext, name: &str) -> Result<String, FnOutput> {
    if ctx.guild_id.is_empty() {
        Err(FnOutput::error(name, crate::error_messages::not_in_guild()))
    } else {
        Ok(ctx.guild_id.clone())
    }
}

pub fn user_or_author(
    args: &[String],
    i: usize,
    label: &str,
    ctx: &DiscordContext,
    _name: &str,
) -> Result<String, String> {
    match args.get(i) {
        Some(s) if !s.trim().is_empty() => match s.trim().parse::<u64>() {
            Ok(v) if v > 0 => Ok(v.to_string()),
            _ => Err(crate::error_messages::expected_snowflake(
                i + 1,
                label,
                s.trim(),
            )),
        },
        _ => Ok(ctx.author_id.clone()),
    }
}

pub fn forget(ctx: &DiscordContext, keys: Vec<String>) {
    tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            let mut cache = ctx.var_cache.lock().await;
            for key in keys {
                cache.remove(&key);
            }
        })
    });
}

