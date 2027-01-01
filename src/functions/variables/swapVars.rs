use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::variables::varutil;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let a = crate::tryf!("swapVars", text(&args, 0, "first"));
    let b = crate::tryf!("swapVars", text(&args, 1, "second"));
    let db = crate::tryf!(
        "swapVars",
        varutil::database(ctx, "swapVars").map_err(|_| "no database available".to_string())
    );
    let bot_id = ctx.bot_id.clone();
    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current()
            .block_on(crate::db::swap_global_vars(&db, &bot_id, &a, &b))
    });
    match result {
        Ok(()) => {
            varutil::forget(
                ctx,
                vec![varutil::global_key(ctx, &a), varutil::global_key(ctx, &b)],
            );
            FnOutput::Empty
        }
        Err(e) => FnOutput::error("swapVars", e),
    }
}
