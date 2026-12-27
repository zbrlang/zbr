use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    use chrono::{Offset, TimeZone};
    let tz = tz_arg(args, 0, ctx)?;
    let secs = tz
        .offset_from_utc_datetime(&chrono::Utc::now().naive_utc())
        .fix()
        .local_minus_utc();
    let sign = if secs < 0 { '-' } else { '+' };
    let abs = secs.abs();
    Ok(format!(
        "{}{:02}:{:02}",
        sign,
        abs / 3600,
        (abs % 3600) / 60
    ))
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("timezoneOffset", message),
    }
}
