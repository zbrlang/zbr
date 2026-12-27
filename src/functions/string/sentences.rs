use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?;
    let re = regex::Regex::new(r"[.!?]+(?:\s+|$)").map_err(|e| e.to_string())?;
    Ok(re
        .split(&t)
        .filter(|s| !s.trim().is_empty())
        .count()
        .to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("sentences", message),
    }
}
