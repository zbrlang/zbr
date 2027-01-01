use crate::bot::Bot;
use crate::executor::RunContext;
use crate::functions::schedule::helpers::{parse_cron, parse_timezone};
use serenity::prelude::Context;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

static STARTED: AtomicBool = AtomicBool::new(false);

const CHECK_INTERVAL_SECS: u64 = 15;
const CLEANUP_EVERY_TICKS: u64 = 240;

pub fn start(bot: Bot, ctx: Context) {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }

    tokio::spawn(async move {
        let mut ticks: u64 = 0;
        loop {
            tokio::time::sleep(Duration::from_secs(CHECK_INTERVAL_SECS)).await;
            run_due(&bot, &ctx).await;
            crate::db::expire_vars(&bot.db).await;
            if ticks % CLEANUP_EVERY_TICKS == 0 {
                crate::db::cleanup_old_trackers(&bot.db).await;
            }
            ticks += 1;
        }
    });
}

pub fn next_run_after(schedule: &crate::db::Schedule, now: i64) -> Option<i64> {
    match schedule.kind.as_str() {
        "cron" => {
            let cron = parse_cron(&schedule.spec).ok()?;
            cron.next_after(now, parse_timezone(&schedule.timezone))
        }
        "every" => {
            let seconds: i64 = schedule.spec.parse().ok()?;
            Some(now + seconds.max(1))
        }
        _ => None,
    }
}

async fn run_due(bot: &Bot, ctx: &Context) {
    let now = chrono::Utc::now().timestamp();
    let due = match crate::db::due_schedules(&bot.db, &bot.bot_id, now).await {
        Ok(due) => due,
        Err(_) => {
            return;
        }
    };

    for schedule in due {
        match next_run_after(&schedule, now) {
            Some(next) => {
                let _ = crate::db::set_schedule_next_run(
                    &bot.db,
                    &bot.bot_id,
                    &schedule.guild_id,
                    &schedule.name,
                    next,
                )
                .await;
            }
            None => {
                let _ = crate::db::delete_schedule(
                    &bot.db,
                    &bot.bot_id,
                    &schedule.guild_id,
                    &schedule.name,
                )
                .await;
            }
        }

        let mut options = HashMap::new();
        options.insert("name".to_string(), schedule.name.clone());
        options.insert("type".to_string(), schedule.kind.clone());
        options.insert("data".to_string(), schedule.data.clone());

        let context = RunContext {
            author_id: String::new(),
            username: String::new(),
            channel_id: schedule.channel_id.clone(),
            guild_id: schedule.guild_id.clone(),
            message: String::new(),
            options,
            options_list: Vec::new(),
            trigger: None,
            command_name: "onSchedule".to_string(),
            trigger_message_id: Some(schedule.name.clone()),
            custom_id: None,
            modal_values: HashMap::new(),
            selected_values: vec![],
        };

        bot.run_event_command(ctx, "onSchedule", context).await;
    }
}
