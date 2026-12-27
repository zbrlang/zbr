use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    use chrono::Datelike;
    let now = crate::functions::time::helpers::now(ctx);
    let month = int_or(args, 0, "month", 1, 12, now.month() as i64)? as u32;
    let year = int_or(args, 1, "year", 1, 9999, now.year() as i64)? as i32;
    let first = chrono::NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| "invalid month or year".to_string())?;
    let next = if month == 12 {
        chrono::NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        chrono::NaiveDate::from_ymd_opt(year, month + 1, 1)
    }
    .ok_or_else(|| "invalid month or year".to_string())?;
    Ok((next - first).num_days().to_string())
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("daysInMonth", message),
    }
}
