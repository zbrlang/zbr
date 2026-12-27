use crate::context::{DiscordContext, FnOutput};

pub fn number(value: f64) -> serde_json::Value {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        serde_json::json!(value as i64)
    } else {
        serde_json::json!(value)
    }
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => return FnOutput::error("userRank", crate::error_messages::required(1, "varName")),
    };
    let user_id = args
        .get(1)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| ctx.author_id.clone());
    let guild_id = args
        .get(2)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| ctx.guild_id.clone());
    if guild_id.is_empty() {
        return FnOutput::error("userRank", crate::error_messages::not_in_guild());
    }
    let db = match &ctx.db {
        Some(d) => d.clone(),
        None => return FnOutput::error("userRank", "no database available"),
    };
    let bot_id = ctx.bot_id.clone();

    let ranked = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            crate::db::ranked_user_vars(&db, &bot_id, &guild_id, &name).await
        })
    });

    let rank = ranked
        .iter()
        .position(|(id, _)| *id == user_id)
        .map(|i| i + 1)
        .unwrap_or(0);
    FnOutput::Text(rank.to_string())
}
