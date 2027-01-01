use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::variables::varutil;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = crate::tryf!("decrVar", text(&args, 0, "name"));
    let amount = if args.get(1).map(|s| s.trim().is_empty()).unwrap_or(true) {
        1.0
    } else {
        crate::tryf!("decrVar", num(&args, 1, "amount"))
    };
    varutil::adjust(ctx, "decrVar", "global", "", &name, -amount)
}
