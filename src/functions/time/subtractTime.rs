use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let ts = int(args, 0, "timestamp", -62_135_596_800, 253_402_300_799)?;
    let d = text(args, 1, "duration")?;
    let secs = crate::functions::cooldown::helpers::parse_duration(&d)
        .map_err(|_| crate::error_messages::expected_duration(2, "duration", &d))?;
    Ok(ts.saturating_sub(secs).to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("subtractTime", message),
    }
}
