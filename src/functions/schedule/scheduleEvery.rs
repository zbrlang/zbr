use super::helpers::{
    channel_arg, current_timezone, data_arg, require_name, save, MIN_INTERVAL_SECS,
};
use crate::context::{DiscordContext, FnOutput};
use crate::functions::cooldown::helpers::parse_duration;

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = match require_name("scheduleEvery", &args) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let duration = match args.get(1) {
        Some(d) if !d.is_empty() => d.clone(),
        _ => {
            return FnOutput::error(
                "scheduleEvery",
                crate::error_messages::required(2, "duration"),
            )
        }
    };
    let channel_id = match channel_arg(&args, 2, ctx, "scheduleEvery") {
        Ok(c) => c,
        Err(e) => return e,
    };
    let data = match data_arg(&args, 3, "scheduleEvery") {
        Ok(d) => d,
        Err(e) => return e,
    };

    let seconds = match parse_duration(&duration) {
        Ok(s) => s,
        Err(e) => return FnOutput::error("scheduleEvery", e),
    };
    if seconds < MIN_INTERVAL_SECS {
        return FnOutput::error(
            "scheduleEvery",
            format!("duration must be at least {} seconds", MIN_INTERVAL_SECS),
        );
    }

    let next_run = chrono::Utc::now().timestamp() + seconds;
    let tz = current_timezone(ctx);
    save(
        "scheduleEvery",
        ctx,
        &name,
        "every",
        &seconds.to_string(),
        &channel_id,
        tz.name(),
        next_run,
        &data,
    )
}
