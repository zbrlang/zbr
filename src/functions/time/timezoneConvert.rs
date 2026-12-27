use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    use chrono::TimeZone;
    let t = text(args, 0, "datetime")?;
    let t = t.trim();
    let from = tz_arg(args, 1, ctx)?;
    let to = tz_arg(args, 2, ctx)?;
    let format = sep(args, 3, "%Y-%m-%d %H:%M:%S");
    let naive = [
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%dT%H:%M",
    ]
    .iter()
    .find_map(|f| chrono::NaiveDateTime::parse_from_str(t, f).ok())
    .ok_or_else(|| {
        format!(
            "could not read \"{}\" as a date and time like 2024-01-31 18:30",
            t
        )
    })?;
    let at = from
        .from_local_datetime(&naive)
        .earliest()
        .ok_or_else(|| "that time does not exist in this time zone".to_string())?;
    crate::functions::time::helpers::format_datetime(&at.with_timezone(&to), &format)
        .ok_or_else(|| "invalid format".to_string())
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("timezoneConvert", message),
    }
}
