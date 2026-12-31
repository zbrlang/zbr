use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let key = text(args, 0, "apiKey")?;
    let t = text(args, 1, "text")?;
    let model = maybe(args, 2);
    let system = "Reply with exactly one word: positive, neutral or negative, describing the feeling of the text.";
    let answer =
        crate::functions::ai::helpers::ask(&key, system, &t, &model, 10, 0.0)?.to_lowercase();
    Ok(["positive", "negative", "neutral"]
        .iter()
        .find(|w| answer.contains(**w))
        .unwrap_or(&"neutral")
        .to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("aiSentiment", message),
    }
}
