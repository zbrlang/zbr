use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let key = text(args, 0, "apiKey")?;
    let t = text(args, 1, "text")?;
    let model = maybe(args, 2);
    let system = "You rate messages for a moderation bot. Reply with only a whole number from 0 (harmless) to 100 (severe harassment, threats, hate or explicit content).";
    let answer = crate::functions::ai::helpers::ask(&key, system, &t, &model, 10, 0.0)?;
    let digits: String = answer
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    let score: u32 = digits
        .parse()
        .map_err(|_| "the AI did not return a score".to_string())?;
    Ok(score.min(100).to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("aiModerate", message),
    }
}
