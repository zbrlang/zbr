use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    use chrono::Datelike;
    let ts = int(args, 0, "timestamp", -62_135_596_800, 253_402_300_799)?;
    let from = chrono::DateTime::from_timestamp(ts, 0)
        .ok_or_else(|| crate::error_messages::expected_integer(1, "timestamp", &args[0]))?;
    let now = chrono::Utc::now();
    let mut years = now.year() - from.year();
    if (now.month(), now.day()) < (from.month(), from.day()) {
        years -= 1;
    }
    Ok(years.max(0).to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("ageFrom", message),
    }
}
