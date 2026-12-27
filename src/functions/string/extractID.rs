use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?;
    let re = regex::Regex::new(r"\d{17,20}").map_err(|e| e.to_string())?;
    Ok(re
        .find(&t)
        .map(|m| m.as_str().to_string())
        .unwrap_or_default())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("extractID", message),
    }
}
