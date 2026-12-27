use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "number")?;
    let digits = t.trim().trim_start_matches('-');
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err(crate::error_messages::expected_integer(1, "number", &t));
    }
    Ok(digits
        .chars()
        .filter_map(|c| c.to_digit(10))
        .sum::<u32>()
        .to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("digitSum", message),
    }
}
