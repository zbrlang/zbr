use crate::context::{DiscordContext, FnOutput};
use regex::Regex;

/// ZregexCapture{text;pattern;index}
/// Returns capture group `index` of the first match of `pattern` in `text`.
/// Index 0 is the whole match, 1..N are capture groups.
/// Returns an empty string when the pattern does not match, or when the group
/// exists but did not participate in the match.
pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let text = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    let pattern = match args.get(1) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            return FnOutput::error(
                "regexCapture",
                crate::error_messages::required(2, "pattern"),
            )
        }
    };
    let index = match args.get(2) {
        Some(s) if !s.is_empty() => match s.parse::<usize>() {
            Ok(n) => n,
            Err(_) => {
                return FnOutput::error(
                    "regexCapture",
                    crate::error_messages::expected_number(3, "index", s),
                )
            }
        },
        _ => return FnOutput::error("regexCapture", crate::error_messages::required(3, "index")),
    };

    let re = match Regex::new(&pattern) {
        Ok(re) => re,
        Err(e) => {
            return FnOutput::error(
                "regexCapture",
                crate::error_messages::action_failed_reason("compile regex", &e.to_string()),
            )
        }
    };

    let max = re.captures_len().saturating_sub(1);
    if index > max {
        return FnOutput::error(
            "regexCapture",
            crate::error_messages::out_of_range(3, "index", 0, max as i64, index as i64),
        );
    }

    match re.captures(&text) {
        Some(caps) => match caps.get(index) {
            Some(m) => FnOutput::Text(m.as_str().to_string()),
            None => FnOutput::Text(String::new()),
        },
        None => FnOutput::Text(String::new()),
    }
}
