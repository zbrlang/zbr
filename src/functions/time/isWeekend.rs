use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    use chrono::TimeZone;
    let tz = tz_arg(args, 1, ctx)?;
    let ts = int_or(
        args,
        0,
        "timestamp",
        -62_135_596_800,
        253_402_300_799,
        chrono::Utc::now().timestamp(),
    )?;
    let at = chrono::Utc
        .timestamp_opt(ts, 0)
        .single()
        .ok_or_else(|| "invalid timestamp".to_string())?
        .with_timezone(&tz);
    let date = at.date_naive();
    use chrono::Datelike;
    Ok(yes(date.weekday().number_from_monday() >= 6))
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("isWeekend", message),
    }
}
