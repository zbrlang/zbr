use super::helpers::{channel_arg, current_timezone, data_arg, require_name, save};
use crate::context::{DiscordContext, FnOutput};
use crate::functions::cooldown::helpers::parse_duration;

pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let name = match require_name("scheduleOnce", &args) {
        Ok(n) => n,
        Err(e) => return e,
    };
    let when = match args.get(1) {
        Some(w) if !w.is_empty() => w.clone(),
        _ => return FnOutput::error("scheduleOnce", crate::error_messages::required(2, "time")),
    };
    let channel_id = match channel_arg(&args, 2, ctx, "scheduleOnce") {
        Ok(c) => c,
        Err(e) => return e,
    };
    let data = match data_arg(&args, 3, "scheduleOnce") {
        Ok(d) => d,
        Err(e) => return e,
    };

    let now = chrono::Utc::now().timestamp();
    let next_run = if when.chars().all(|c| c.is_ascii_digit()) {
        match when.parse::<i64>() {
            Ok(timestamp) => timestamp,
            Err(_) => {
                return FnOutput::error(
                    "scheduleOnce",
                    crate::error_messages::expected_integer(2, "time", &when),
                )
            }
        }
    } else {
        match parse_duration(&when) {
            Ok(seconds) => now.saturating_add(seconds),
            Err(e) => return FnOutput::error("scheduleOnce", e),
        }
    };
    if next_run <= now {
        return FnOutput::error("scheduleOnce", "time must be in the future");
    }

    let tz = current_timezone(ctx);
    save(
        "scheduleOnce",
        ctx,
        &name,
        "once",
        &next_run.to_string(),
        &channel_id,
        tz.name(),
        next_run,
        &data,
    )
}
