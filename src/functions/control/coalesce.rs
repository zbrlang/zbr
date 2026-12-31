use crate::context::{DiscordContext, FnOutput};

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    Ok(args
        .iter()
        .find(|s| !s.trim().is_empty())
        .cloned()
        .unwrap_or_default())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("coalesce", message),
    }
}
