use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?.to_lowercase();
    let words: Vec<String> = args
        .iter()
        .skip(1)
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .collect();
    if words.is_empty() {
        return Err(crate::error_messages::required(2, "word"));
    }
    Ok(yes(words.iter().any(|w| t.contains(w.as_str()))))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("containsAny", message),
    }
}
