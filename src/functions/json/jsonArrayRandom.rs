use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    use rand::seq::SliceRandom;
    let keys = keys_from(&args, 0);
    if keys.is_empty() {
        return FnOutput::error("jsonArrayRandom", crate::error_messages::required(1, "key"));
    }
    with_array("jsonArrayRandom", ctx, &keys, |arr| {
        FnOutput::Text(
            arr.choose(&mut rand::thread_rng())
                .map(show)
                .unwrap_or_default(),
        )
    })
}
