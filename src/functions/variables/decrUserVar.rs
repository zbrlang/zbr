use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::variables::varutil;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = crate::tryf!("decrUserVar", text(&args, 0, "name"));
    let amount = if args.get(1).map(|s| s.trim().is_empty()).unwrap_or(true) {
        1.0
    } else {
        crate::tryf!("decrUserVar", num(&args, 1, "amount"))
    };
    let user = crate::tryf!(
        "decrUserVar",
        varutil::user_or_author(&args, 2, "userID", ctx, "decrUserVar")
    );
    varutil::adjust(ctx, "decrUserVar", "user", &user, &name, -amount)
}
