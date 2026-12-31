use crate::context::{DiscordContext, FnOutput};

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    Ok(ctx.trigger.clone().unwrap_or_default())
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("commandPrefix", message),
    }
}
