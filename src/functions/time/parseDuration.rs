use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "duration")?;
    let t = t.trim().to_lowercase();
    let unit = sep(args, 1, "seconds").to_lowercase();
    let divisor = match unit.as_str() {
        "seconds" => 1.0,
        "minutes" => 60.0,
        "hours" => 3600.0,
        "days" => 86400.0,
        "weeks" => 604800.0,
        _ => {
            return Err(crate::error_messages::expected_choice(
                2,
                "unit",
                "seconds, minutes, hours, days, weeks",
                &unit,
            ))
        }
    };
    let bad = || crate::error_messages::expected_duration(1, "duration", &t);
    let total: f64 = if t.contains(':') {
        let parts: Vec<&str> = t.split(':').collect();
        if parts.len() > 3 {
            return Err(bad());
        }
        let mut secs = 0.0;
        for p in parts {
            let v: f64 = p.trim().parse().map_err(|_| bad())?;
            if v < 0.0 {
                return Err(bad());
            }
            secs = secs * 60.0 + v;
        }
        secs
    } else if let Ok(v) = t.parse::<f64>() {
        if v < 0.0 {
            return Err(bad());
        }
        v
    } else {
        let re = regex::Regex::new(r"(\d+(?:\.\d+)?)\s*([a-z]+)").map_err(|e| e.to_string())?;
        let mut sum = 0.0;
        let mut found = false;
        for cap in re.captures_iter(&t) {
            let n: f64 = cap[1].parse().map_err(|_| bad())?;
            let size = match &cap[2] {
                "y" | "yr" | "yrs" | "year" | "years" => 31_536_000.0,
                "w" | "wk" | "wks" | "week" | "weeks" => 604_800.0,
                "d" | "day" | "days" => 86_400.0,
                "h" | "hr" | "hrs" | "hour" | "hours" => 3_600.0,
                "m" | "min" | "mins" | "minute" | "minutes" => 60.0,
                "s" | "sec" | "secs" | "second" | "seconds" => 1.0,
                _ => return Err(bad()),
            };
            sum += n * size;
            found = true;
        }
        if !found {
            return Err(bad());
        }
        sum
    };
    Ok(fmt_num(total / divisor))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("parseDuration", message),
    }
}
