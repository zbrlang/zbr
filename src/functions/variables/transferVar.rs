use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::variables::varutil;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = crate::tryf!("transferVar", text(&args, 0, "name"));
    let from = crate::tryf!("transferVar", snowflake(&args, 1, "fromID")).to_string();
    let to = crate::tryf!("transferVar", snowflake(&args, 2, "toID")).to_string();
    let amount = crate::tryf!("transferVar", num(&args, 3, "amount"));
    if amount <= 0.0 {
        return FnOutput::error("transferVar", "amount must be greater than zero");
    }
    if from == to {
        return FnOutput::error(
            "transferVar",
            "the sender and the receiver must be different",
        );
    }
    let db = crate::tryf!(
        "transferVar",
        varutil::database(ctx, "transferVar").map_err(|_| "no database available".to_string())
    );
    let guild = crate::tryf!(
        "transferVar",
        varutil::guild(ctx, "transferVar").map_err(|_| crate::error_messages::not_in_guild())
    );
    let bot_id = ctx.bot_id.clone();
    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(crate::db::transfer_user_var(
            &db, &bot_id, &guild, &name, &from, &to, amount,
        ))
    });
    match result {
        Ok((from_now, to_now)) => {
            varutil::forget(
                ctx,
                vec![
                    varutil::user_key(ctx, &from, &name),
                    varutil::user_key(ctx, &to, &name),
                ],
            );
            FnOutput::Text(serde_json::json!({"from": from_now, "to": to_now}).to_string())
        }
        Err(e) => FnOutput::error("transferVar", e),
    }
}
