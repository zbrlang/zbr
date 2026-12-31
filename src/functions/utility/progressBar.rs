use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let current = num(args, 0, "current")?;
    let max = num(args, 1, "max")?;
    if max <= 0.0 {
        return Err("max must be greater than zero".to_string());
    }
    let len = int_or(args, 2, "length", 1, 100, 10)? as usize;
    let filled = sep(args, 3, "\u{2588}");
    let empty = sep(args, 4, "\u{2591}");
    if filled.chars().count() > 8 || empty.chars().count() > 8 {
        return Err("filled and empty can be at most 8 characters".to_string());
    }
    let done = ((current / max).clamp(0.0, 1.0) * len as f64).round() as usize;
    Ok(format!(
        "{}{}",
        filled.repeat(done),
        empty.repeat(len - done)
    ))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("progressBar", message),
    }
}
