use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let a = text(args, 0, "first")?;
    let b = text(args, 1, "second")?;
    let a: Vec<char> = a.chars().take(5000).collect();
    let b: Vec<char> = b.chars().take(5000).collect();
    let longest = a.len().max(b.len()) as f64;
    let percent = (1.0 - levenshtein(&a, &b) as f64 / longest) * 100.0;
    Ok(fmt_num((percent * 100.0).round() / 100.0))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("similarity", message),
    }
}
