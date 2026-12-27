use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let ts = int(args, 0, "timestamp", -62_135_596_800, 253_402_300_799)?;
    Ok((ts - chrono::Utc::now().timestamp()).max(0).to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("timeUntil", message),
    }
}
