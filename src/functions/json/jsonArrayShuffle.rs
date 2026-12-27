use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    use rand::seq::SliceRandom;
    let keys = keys_from(&args, 0);
    if keys.is_empty() {
        return FnOutput::error(
            "jsonArrayShuffle",
            crate::error_messages::required(1, "key"),
        );
    }
    with_array_mut("jsonArrayShuffle", ctx, &keys, |arr| {
        arr.shuffle(&mut rand::thread_rng());
        FnOutput::Empty
    })
}
