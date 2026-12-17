use crate::context::{DiscordContext, FnOutput};
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, TimeZone, Timelike};
use chrono_tz::Tz;
use sqlx::SqlitePool;
use std::sync::Arc;

pub const MAX_SCHEDULES_PER_SERVER: i64 = 25;
pub const MIN_INTERVAL_SECS: i64 = 60;

pub struct CronSchedule {
    minutes: Vec<bool>,
    hours: Vec<bool>,
    days: Vec<bool>,
    months: Vec<bool>,
    weekdays: Vec<bool>,
    days_any: bool,
    weekdays_any: bool,
}

fn parse_field(field: &str, min: u32, max: u32, name: &str) -> Result<(Vec<bool>, bool), String> {
    let mut allowed = vec![false; (max + 1) as usize];
    let mut any = false;

    for part in field.split(',') {
        let (range, step) = match part.split_once('/') {
            Some((range, step)) => {
                let step: u32 = step
                    .parse()
                    .map_err(|_| format!("invalid step in {} field: '{}'", name, part))?;
                if step == 0 {
                    return Err(format!("step cannot be zero in {} field", name));
                }
                (range, step)
            }
            None => (part, 1),
        };

        let (start, end) = if range == "*" {
            if step == 1 {
                any = true;
            }
            (min, max)
        } else if let Some((a, b)) = range.split_once('-') {
            let a: u32 = a
                .parse()
                .map_err(|_| format!("invalid {} value: '{}'", name, part))?;
            let b: u32 = b
                .parse()
                .map_err(|_| format!("invalid {} value: '{}'", name, part))?;
            (a, b)
        } else {
            let a: u32 = range
                .parse()
                .map_err(|_| format!("invalid {} value: '{}'", name, part))?;
            if part.contains('/') {
                (a, max)
            } else {
                (a, a)
            }
        };

        if start < min || end > max || start > end {
            return Err(format!(
                "{} must be between {} and {}: '{}'",
                name, min, max, part
            ));
        }

        let mut value = start;
        while value <= end {
            allowed[value as usize] = true;
            value += step;
        }
    }

    Ok((allowed, any))
}

pub fn parse_cron(expression: &str) -> Result<CronSchedule, String> {
    let fields: Vec<&str> = expression.split_whitespace().collect();
    if fields.len() != 5 {
        return Err(format!(
            "expected 5 fields (minute hour day month weekday), got {}: '{}'",
            fields.len(),
            expression
        ));
    }

    let (minutes, _) = parse_field(fields[0], 0, 59, "minute")?;
    let (hours, _) = parse_field(fields[1], 0, 23, "hour")?;
    let (days, days_any) = parse_field(fields[2], 1, 31, "day")?;
    let (months, _) = parse_field(fields[3], 1, 12, "month")?;
    let (mut weekdays, weekdays_any) = parse_field(fields[4], 0, 7, "weekday")?;
    if weekdays[7] {
        weekdays[0] = true;
    }

    Ok(CronSchedule {
        minutes,
        hours,
        days,
        months,
        weekdays,
        days_any,
        weekdays_any,
    })
}

impl CronSchedule {
    fn day_matches(&self, date: NaiveDate) -> bool {
        if !self.months[date.month() as usize] {
            return false;
        }
        let day = self.days[date.day() as usize];
        let weekday = self.weekdays[date.weekday().num_days_from_sunday() as usize];
        match (self.days_any, self.weekdays_any) {
            (true, true) => true,
            (false, true) => day,
            (true, false) => weekday,
            (false, false) => day || weekday,
        }
    }

    pub fn next_after(&self, after: i64, tz: Tz) -> Option<i64> {
        let start = tz.timestamp_opt(after, 0).single()?.naive_local();
        let mut current: NaiveDateTime =
            start.with_second(0)?.with_nanosecond(0)? + Duration::minutes(1);
        let limit = start + Duration::days(366 * 5);

        while current <= limit {
            if !self.day_matches(current.date()) {
                current = current.date().succ_opt()?.and_hms_opt(0, 0, 0)?;
                continue;
            }
            if !self.hours[current.hour() as usize] {
                current = current.with_minute(0)? + Duration::hours(1);
                continue;
            }
            if !self.minutes[current.minute() as usize] {
                current += Duration::minutes(1);
                continue;
            }
            if let Some(found) = tz.from_local_datetime(&current).earliest() {
                if found.timestamp() > after {
                    return Some(found.timestamp());
                }
            }
            current += Duration::minutes(1);
        }
        None
    }
}

pub fn parse_timezone(name: &str) -> Tz {
    name.parse().unwrap_or(chrono_tz::Asia::Tokyo)
}

pub fn current_timezone(ctx: &DiscordContext) -> Tz {
    let name = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async { ctx.timezone.lock().await.clone() })
    });
    parse_timezone(&name)
}

pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

pub fn require_name(function: &str, args: &[String]) -> Result<String, FnOutput> {
    match args.get(0) {
        Some(name) if !name.is_empty() => {
            if valid_name(name) {
                Ok(name.clone())
            } else {
                Err(FnOutput::error(
                    function,
                    format!("name must be 1-32 letters, numbers, '-' or '_': '{}'", name),
                ))
            }
        }
        _ => Err(FnOutput::error(
            function,
            crate::error_messages::required(1, "name"),
        )),
    }
}

pub fn require_guild(function: &str, ctx: &DiscordContext) -> Result<String, FnOutput> {
    if ctx.guild_id.is_empty() {
        Err(FnOutput::error(
            function,
            crate::error_messages::not_in_guild(),
        ))
    } else {
        Ok(ctx.guild_id.clone())
    }
}

pub fn require_db(function: &str, ctx: &DiscordContext) -> Result<Arc<SqlitePool>, FnOutput> {
    match &ctx.db {
        Some(db) => Ok(db.clone()),
        None => Err(FnOutput::error(
            function,
            crate::error_messages::not_available("database"),
        )),
    }
}

pub fn channel_arg(
    args: &[String],
    position: usize,
    ctx: &DiscordContext,
    function: &str,
) -> Result<String, FnOutput> {
    match args.get(position) {
        Some(id) if !id.is_empty() => {
            if id.parse::<u64>().is_ok() {
                Ok(id.clone())
            } else {
                Err(FnOutput::error(
                    function,
                    crate::error_messages::expected_snowflake(position + 1, "channel ID", id),
                ))
            }
        }
        _ => Ok(ctx.channel_id.clone()),
    }
}

pub const MAX_DATA_LEN: usize = 1000;

pub fn data_arg(args: &[String], position: usize, function: &str) -> Result<String, FnOutput> {
    let data = args.get(position).cloned().unwrap_or_default();
    if data.chars().count() > MAX_DATA_LEN {
        return Err(FnOutput::error(
            function,
            crate::error_messages::too_long(
                position + 1,
                "data",
                MAX_DATA_LEN,
                data.chars().count(),
            ),
        ));
    }
    Ok(data)
}

pub fn save(
    function: &str,
    ctx: &DiscordContext,
    name: &str,
    kind: &str,
    spec: &str,
    channel_id: &str,
    timezone: &str,
    next_run: i64,
    data: &str,
) -> FnOutput {
    let guild_id = match require_guild(function, ctx) {
        Ok(g) => g,
        Err(e) => {
            return e;
        }
    };
    let db = match require_db(function, ctx) {
        Ok(d) => d,
        Err(e) => {
            return e;
        }
    };
    let bot_id = ctx.bot_id.clone();

    let result = tokio::task::block_in_place(|| {
        tokio::runtime::Handle::current().block_on(async {
            let exists = crate::db::get_schedule(&db, &bot_id, &guild_id, name)
                .await?
                .is_some();
            if !exists {
                let count = crate::db::count_schedules(&db, &bot_id, &guild_id).await?;
                if count >= MAX_SCHEDULES_PER_SERVER {
                    return Ok(false);
                }
            }
            crate::db::set_schedule(
                &db, &bot_id, &guild_id, name, kind, spec, channel_id, timezone, next_run, data,
            )
            .await?;
            Ok::<bool, sqlx::Error>(true)
        })
    });

    match result {
        Ok(true) => FnOutput::Empty,
        Ok(false) => FnOutput::error(
            function,
            format!(
                "a server can have at most {} schedules",
                MAX_SCHEDULES_PER_SERVER
            ),
        ),
        Err(e) => FnOutput::error(
            function,
            crate::error_messages::action_failed_reason("save schedule", &e.to_string()),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(tz: Tz, y: i32, mo: u32, d: u32, h: u32, mi: u32) -> i64 {
        tz.with_ymd_and_hms(y, mo, d, h, mi, 0)
            .single()
            .unwrap()
            .timestamp()
    }

    #[test]
    fn every_day_at_nine() {
        let cron = parse_cron("0 9 * * *").unwrap();
        let tz = chrono_tz::UTC;
        assert_eq!(
            cron.next_after(at(tz, 2026, 1, 1, 8, 30), tz),
            Some(at(tz, 2026, 1, 1, 9, 0))
        );
        assert_eq!(
            cron.next_after(at(tz, 2026, 1, 1, 9, 0), tz),
            Some(at(tz, 2026, 1, 2, 9, 0))
        );
    }

    #[test]
    fn steps_ranges_and_lists() {
        let cron = parse_cron("*/15 9-17 * * 1-5").unwrap();
        let tz = chrono_tz::UTC;
        assert_eq!(
            cron.next_after(at(tz, 2026, 1, 2, 17, 50), tz),
            Some(at(tz, 2026, 1, 5, 9, 0))
        );
        assert_eq!(
            cron.next_after(at(tz, 2026, 1, 5, 9, 1), tz),
            Some(at(tz, 2026, 1, 5, 9, 15))
        );
        let list = parse_cron("5,35 * * * *").unwrap();
        assert_eq!(
            list.next_after(at(tz, 2026, 1, 1, 0, 6), tz),
            Some(at(tz, 2026, 1, 1, 0, 35))
        );
    }

    #[test]
    fn timezone_is_respected() {
        let cron = parse_cron("0 9 * * *").unwrap();
        let tz = chrono_tz::Asia::Tokyo;
        assert_eq!(
            cron.next_after(at(tz, 2026, 1, 1, 8, 0), tz),
            Some(at(tz, 2026, 1, 1, 9, 0))
        );
    }

    #[test]
    fn sunday_can_be_zero_or_seven() {
        let tz = chrono_tz::UTC;
        let a = parse_cron("0 0 * * 0")
            .unwrap()
            .next_after(at(tz, 2026, 1, 1, 0, 0), tz);
        let b = parse_cron("0 0 * * 7")
            .unwrap()
            .next_after(at(tz, 2026, 1, 1, 0, 0), tz);
        assert_eq!(a, b);
        assert_eq!(a, Some(at(tz, 2026, 1, 4, 0, 0)));
    }

    #[test]
    fn bad_expressions_are_rejected() {
        for bad in [
            "",
            "* * * *",
            "60 * * * *",
            "* 24 * * *",
            "* * 0 * *",
            "* * * 13 *",
            "*/0 * * * *",
            "a b c d e",
            "5-1 * * * *",
        ] {
            assert!(parse_cron(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn impossible_dates_give_none() {
        let cron = parse_cron("0 0 31 2 *").unwrap();
        assert_eq!(cron.next_after(0, chrono_tz::UTC), None);
    }

    #[test]
    fn names_are_checked() {
        assert!(valid_name("daily-report_1"));
        assert!(!valid_name(""));
        assert!(!valid_name("has space"));
        assert!(!valid_name(&"a".repeat(33)));
    }
}
