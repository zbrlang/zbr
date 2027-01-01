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

pub fn global_key(ctx: &DiscordContext, name: &str) -> String {
    format!("global:{}:{}", name, ctx.bot_id)
}

pub fn user_key(ctx: &DiscordContext, user_id: &str, name: &str) -> String {
    format!("user:{}:{}:{}:{}", ctx.guild_id, user_id, name, ctx.bot_id)
}

pub fn adjust(
    ctx: &DiscordContext,
    function: &str,
    scope: &str,
    user_id: &str,
    name: &str,
    delta: f64,
) -> FnOutput {
    let db = match database(ctx, function) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let guild_id = if scope == "user" {
        match guild(ctx, function) {
            Ok(g) => g,
            Err(e) => return e,
        }
    } else {
        String::new()
    };
    let bot_id = ctx.bot_id.clone();
    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(crate::db::adjust_var(
            &db, scope, &bot_id, &guild_id, user_id, name, delta,
        ))
    });
    match result {
        Ok(value) => {
            let key = if scope == "user" {
                user_key(ctx, user_id, name)
            } else {
                global_key(ctx, name)
            };
            forget(ctx, vec![key]);
            FnOutput::Text(value)
        }
        Err(e) => FnOutput::error(function, e),
    }
}
