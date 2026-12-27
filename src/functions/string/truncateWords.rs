use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?;
    let count = int(args, 1, "count", 1, 100000)? as usize;
    let suffix = match args.get(2) {
        Some(s) => s.clone(),
        None => "...".to_string(),
    };
    let words: Vec<&str> = t.split_whitespace().collect();
    if words.len() <= count {
        return Ok(t);
    }
    Ok(format!("{}{}", words[..count].join(" "), suffix))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("truncateWords", message),
    }
}
