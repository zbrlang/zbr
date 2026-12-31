use crate::context::{DiscordContext, FnOutput};

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    let rest = match &ctx.trigger {
        Some(t) if ctx.message.starts_with(t.as_str()) => &ctx.message[t.len()..],
        _ => ctx.message.as_str(),
    };
    Ok(rest.split_whitespace().last().unwrap_or("").to_string())
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("lastArg", message),
    }
}
