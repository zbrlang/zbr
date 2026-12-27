use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let ts = int(args, 0, "timestamp", -62_135_596_800, 253_402_300_799)?;
    let style = sep(args, 1, "f");
    if !["t", "T", "d", "D", "f", "F", "R"].contains(&style.as_str()) {
        return Err(crate::error_messages::expected_choice(
            2,
            "style",
            "t, T, d, D, f, F, R",
            &style,
        ));
    }
    Ok(format!("<t:{}:{}>", ts, style))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("discordTimestamp", message),
    }
}
