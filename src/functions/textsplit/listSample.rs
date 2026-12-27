use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    use rand::seq::SliceRandom;
    let list = maybe(args, 0);
    let separator = sep(args, 1, ",");
    let parts = items(&list, &separator);
    Ok(parts
        .choose(&mut rand::thread_rng())
        .map(|s| s.to_string())
        .unwrap_or_default())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("listSample", message),
    }
}
