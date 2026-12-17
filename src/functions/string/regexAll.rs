use crate::context::{DiscordContext, FnOutput};
use regex::Regex;

/// ZregexAll{text;pattern}
/// Returns every match of `pattern` in `text`, joined by newlines.
/// Returns an empty string when the pattern does not match.
pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let text = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    let pattern = match args.get(1) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => return FnOutput::error("regexAll", crate::error_messages::required(2, "pattern")),
    };

    let re = match Regex::new(&pattern) {
        Ok(re) => re,
        Err(e) => {
            return FnOutput::error(
                "regexAll",
                crate::error_messages::action_failed_reason("compile regex", &e.to_string()),
            )
        }
    };

    let matches: Vec<String> = re
        .find_iter(&text)
        .map(|m| m.as_str().to_string())
        .collect();
    FnOutput::Text(matches.join("\n"))
}
