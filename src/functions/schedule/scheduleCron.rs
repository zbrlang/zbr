use super::helpers::{channel_arg, current_timezone, data_arg, parse_cron, require_name, save};
use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = match require_name("scheduleCron", &args) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let expression = match args.get(1) {
        Some(e) if !e.is_empty() => e.clone(),
        _ => {
            return FnOutput::error(
                "scheduleCron",
                crate::error_messages::required(2, "cron expression"),
            )
        }
    };
    let channel_id = match channel_arg(&args, 2, ctx, "scheduleCron") {
        Ok(c) => c,
        Err(e) => return e,
    };
    let data = match data_arg(&args, 3, "scheduleCron") {
        Ok(d) => d,
        Err(e) => return e,
    };

    let cron = match parse_cron(&expression) {
        Ok(c) => c,
        Err(e) => return FnOutput::error("scheduleCron", e),
    };
    let tz = current_timezone(ctx);
    let next_run = match cron.next_after(chrono::Utc::now().timestamp(), tz) {
        Some(t) => t,
        None => return FnOutput::error("scheduleCron", "this expression never runs"),
    };

    save(
        "scheduleCron",
        ctx,
        &name,
        "cron",
        &expression,
        &channel_id,
        tz.name(),
        next_run,
        &data,
    )
}
