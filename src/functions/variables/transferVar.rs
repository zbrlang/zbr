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
