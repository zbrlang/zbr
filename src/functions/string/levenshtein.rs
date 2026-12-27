use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let a = text(args, 0, "first")?;
    let b = text(args, 1, "second")?;
    let a: Vec<char> = a.chars().take(5000).collect();
    let b: Vec<char> = b.chars().take(5000).collect();
    Ok(levenshtein(&a, &b).to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("levenshtein", message),
    }
}
