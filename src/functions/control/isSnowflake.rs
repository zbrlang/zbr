use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = maybe(args, 0);
    Ok(yes((17..=20).contains(&t.len())
        && t.chars().all(|c| c.is_ascii_digit())
        && t.parse::<u64>().is_ok()))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("isSnowflake", message),
    }
}
