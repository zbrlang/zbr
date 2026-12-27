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
    let monday = date - chrono::Duration::days(date.weekday().num_days_from_monday() as i64);
    let local = monday
        .and_hms_opt(0, 0, 0)
        .ok_or_else(|| "invalid date".to_string())?;
    Ok(tz
        .from_local_datetime(&local)
        .earliest()
        .ok_or_else(|| "that time does not exist in this time zone".to_string())?
        .timestamp()
        .to_string())
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("startOfWeek", message),
    }
}
