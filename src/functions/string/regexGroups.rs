use crate::context::{DiscordContext, FnOutput};
use regex::Regex;

/// ZregexGroups{text;pattern}
/// Returns every capture group of the first match of `pattern` in `text`,
/// joined by newlines. Group 0 (the whole match) is excluded.
/// Returns an empty string when the pattern does not match.
pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let text = args
        .get(0)
        .filter(|s| !s.is_empty())
        .cloned()
        .unwrap_or_default();
    let pattern = match args.get(1) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => return FnOutput::error("regexGroups", crate::error_messages::required(2, "pattern")),
    };

    let re = match Regex::new(&pattern) {
        Ok(re) => re,
        Err(e) => {
            return FnOutput::error(
                "regexGroups",
                crate::error_messages::action_failed_reason("compile regex", &e.to_string()),
            )
        }
    };

    match re.captures(&text) {
        Some(caps) => {
            let groups: Vec<String> = caps
                .iter()
                .skip(1)
                .map(|m| m.map(|g| g.as_str().to_string()).unwrap_or_default())
                .collect();
            FnOutput::Text(groups.join("\n"))
        }
        None => FnOutput::Text(String::new()),
    }
}
