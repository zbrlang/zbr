use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    let rest = match &ctx.trigger {
        Some(t) if ctx.message.starts_with(t.as_str()) => &ctx.message[t.len()..],
        _ => ctx.message.as_str(),
    };
    let n = int(args, 0, "index", -10000, 10000)?;
    if n == 0 {
        return Err(crate::error_messages::out_of_range(1, "index", 1, 10000, 0));
    }
    let words: Vec<&str> = rest.split_whitespace().collect();
    let i = if n > 0 {
        (n - 1) as usize
    } else {
        words.len().wrapping_sub((-n) as usize)
    };
    Ok(words.get(i).map(|w| w.to_string()).unwrap_or_default())
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("arg", message),
    }
}
