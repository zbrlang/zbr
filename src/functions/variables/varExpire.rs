use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::variables::varutil;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = crate::tryf!("varExpire", text(&args, 0, "name"));
    let duration = crate::tryf!("varExpire", text(&args, 1, "duration"));
    let seconds = match crate::functions::cooldown::helpers::parse_duration(&duration) {
        Ok(s) => s,
        Err(_) => {
            return FnOutput::error(
                "varExpire",
                crate::error_messages::expected_duration(2, "duration", &duration),
            )
        }
    };
    let scope = sep(&args, 2, "global").to_lowercase();
    if !["global", "server", "user"].contains(&scope.as_str()) {
        return FnOutput::error(
            "varExpire",
            crate::error_messages::expected_choice(3, "scope", "global, server, user", &scope),
        );
    }
    let db = crate::tryf!(
        "varExpire",
        varutil::database(ctx, "varExpire").map_err(|_| "no database available".to_string())
    );
    let (guild, user) = if scope == "global" {
        (String::new(), String::new())
    } else {
        let g = crate::tryf!(
            "varExpire",
            varutil::guild(ctx, "varExpire").map_err(|_| crate::error_messages::not_in_guild())
        );
        let u = if scope == "user" {
            crate::tryf!(
                "varExpire",
                varutil::user_or_author(&args, 3, "userID", ctx, "varExpire")
            )
        } else {
            String::new()
        };
        (g, u)
    };
    let bot_id = ctx.bot_id.clone();
    let expires = chrono::Utc::now().timestamp().saturating_add(seconds);
    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(crate::db::set_var_expiry(
            &db, &bot_id, &scope, &guild, &user, &name, expires,
        ))
    });
    match result {
        Ok(()) => FnOutput::Empty,
        Err(e) => FnOutput::error(
            "varExpire",
            crate::error_messages::action_failed_reason("set the expiry", &e.to_string()),
        ),
    }
}
