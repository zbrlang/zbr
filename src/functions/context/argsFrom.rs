use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    let rest = match &ctx.trigger {
        Some(t) if ctx.message.starts_with(t.as_str()) => &ctx.message[t.len()..],
        _ => ctx.message.as_str(),
    };
    let n = int(args, 0, "index", 1, 10000)? as usize;
    let words: Vec<&str> = rest.split_whitespace().collect();
    Ok(if n > words.len() {
        String::new()
    } else {
        words[n - 1..].join(" ")
    })
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("argsFrom", message),
    }
}
