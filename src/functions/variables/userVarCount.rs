use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::variables::varutil;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = crate::tryf!("userVarCount", text(&args, 0, "name"));
    let db = crate::tryf!(
        "userVarCount",
        varutil::database(ctx, "userVarCount").map_err(|_| "no database available".to_string())
    );
    let guild = crate::tryf!(
        "userVarCount",
        varutil::guild(ctx, "userVarCount").map_err(|_| crate::error_messages::not_in_guild())
    );
    let bot_id = ctx.bot_id.clone();
    let count = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(crate::db::count_user_var_holders(
            &db, &bot_id, &guild, &name,
        ))
    });
    FnOutput::Text(count.to_string())
}
