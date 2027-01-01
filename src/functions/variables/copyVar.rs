use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::variables::varutil;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let a = crate::tryf!("copyVar", text(&args, 0, "from"));
    let b = crate::tryf!("copyVar", text(&args, 1, "to"));
    let db = crate::tryf!(
        "copyVar",
        varutil::database(ctx, "copyVar").map_err(|_| "no database available".to_string())
    );
    let bot_id = ctx.bot_id.clone();
    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(crate::db::copy_global_var(
            &db, &bot_id, &a, &b, false, true,
        ))
    });
    match result {
        Ok(()) => {
            varutil::forget(
                ctx,
                vec![varutil::global_key(ctx, &a), varutil::global_key(ctx, &b)],
            );
            FnOutput::Empty
        }
        Err(e) => FnOutput::error("copyVar", e),
    }
}
