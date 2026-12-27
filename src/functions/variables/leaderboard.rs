use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => return FnOutput::error("leaderboard", crate::error_messages::required(1, "varName")),
    };
    let limit = match args.get(1).filter(|s| !s.is_empty()) {
        None => 10,
        Some(text) => match text.parse::<i64>() {
            Ok(n) if (1..=100).contains(&n) => n as usize,
            Ok(n) => {
                return FnOutput::error(
                    "leaderboard",
                    crate::error_messages::out_of_range(2, "limit", 1, 100, n),
                )
            }
            Err(_) => {
                return FnOutput::error(
                    "leaderboard",
                    crate::error_messages::expected_integer(2, "limit", text),
                )
            }
        },
    };
    let guild_id = args
        .get(2)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_else(|| ctx.guild_id.clone());
    if guild_id.is_empty() {
        return FnOutput::error("leaderboard", crate::error_messages::not_in_guild());
    }
    let db = match &ctx.db {
        Some(d) => d.clone(),
        None => return FnOutput::error("leaderboard", "no database available"),
    };
    let bot_id = ctx.bot_id.clone();

    let ranked = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async move {
            crate::db::ranked_user_vars(&db, &bot_id, &guild_id, &name).await
        })
    });

    let rows: Vec<serde_json::Value> = ranked
        .into_iter()
        .take(limit)
        .enumerate()
        .map(|(i, (user_id, value))| {
            serde_json::json!({
                "rank": i + 1,
                "userID": user_id,
                "value": crate::functions::variables::userRank::number(value),
            })
        })
        .collect();
    FnOutput::Text(serde_json::Value::Array(rows).to_string())
}
