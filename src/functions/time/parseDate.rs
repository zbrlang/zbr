use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    use chrono::TimeZone;
    let t = text(args, 0, "date")?;
    let t = t.trim();
    let tz = tz_arg(args, 2, ctx)?;
    let format = maybe(args, 1);
    let naive = if !format.trim().is_empty() {
        chrono::NaiveDateTime::parse_from_str(t, format.trim())
            .or_else(|_| {
                chrono::NaiveDate::parse_from_str(t, format.trim())
                    .map(|d| d.and_hms_opt(0, 0, 0).unwrap_or_default())
            })
            .map_err(|_| format!("\"{}\" does not match the format \"{}\"", t, format.trim()))?
    } else {
        if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(t) {
            return Ok(dt.timestamp().to_string());
        }
        let tries = [
            "%Y-%m-%d %H:%M:%S",
            "%Y-%m-%d %H:%M",
            "%Y-%m-%dT%H:%M:%S",
            "%Y-%m-%dT%H:%M",
        ];
        tries
            .iter()
            .find_map(|f| chrono::NaiveDateTime::parse_from_str(t, f).ok())
            .or_else(|| {
                chrono::NaiveDate::parse_from_str(t, "%Y-%m-%d")
                    .ok()
                    .and_then(|d| d.and_hms_opt(0, 0, 0))
            })
            .ok_or_else(|| format!("could not read \"{}\" as a date", t))?
    };
    Ok(tz
        .from_local_datetime(&naive)
        .earliest()
        .ok_or_else(|| "that time does not exist in this time zone".to_string())?
        .timestamp()
        .to_string())
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("parseDate", message),
    }
}
