use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    use chrono::Datelike;
    let year = int_or(
        args,
        0,
        "year",
        1,
        9999,
        crate::functions::time::helpers::now(ctx).year() as i64,
    )?;
    Ok(yes((year % 4 == 0 && year % 100 != 0) || year % 400 == 0))
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("isLeapYear", message),
    }
}
