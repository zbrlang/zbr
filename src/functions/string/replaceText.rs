use crate::context::{DiscordContext, FnOutput};

/// ZreplaceText{text;sample;new;(amount)}
/// Replaces occurrences of 'sample' with 'new' in 'text'.
/// Amount defaults to -1 (replace all). Use a positive integer to limit replacements.
pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let text = &args[0];
    let sample = &args[1];
    let new = &args[2];
    let amount = args
        .get(3)
        .and_then(|s| s.parse::<i64>().ok())
        .unwrap_or(-1);

    if sample.is_empty() {
        return FnOutput::Text(text.clone());
    }

    let limit = if amount < 0 {
        usize::MAX
    } else {
        amount as usize
    };
    let matches = text.matches(sample.as_str()).take(limit).count();
    if text.len().saturating_add(matches.saturating_mul(new.len())) > crate::functions::MAX_TEXT {
        return FnOutput::error("replaceText", "result is too long");
    }
    let result = text.replacen(sample.as_str(), new.as_str(), limit);

    FnOutput::Text(result)
}
