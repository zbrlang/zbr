use crate::context::{DiscordContext, FnOutput};

#[allow(unused_variables)]
fn go(args: &[String], ctx: &DiscordContext) -> Result<String, String> {
    use chrono::Datelike;
    Ok(crate::functions::time::helpers::now(ctx)
        .iso_week()
        .week()
        .to_string())
}

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    match go(&args, ctx) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("calendarWeek", message),
    }
}
