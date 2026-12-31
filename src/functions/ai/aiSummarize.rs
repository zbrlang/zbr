use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let key = text(args, 0, "apiKey")?;
    let t = text(args, 1, "text")?;
    let n = int_or(args, 2, "sentences", 1, 20, 3)?;
    let model = maybe(args, 3);
    let system = format!("Summarize the text in at most {} sentences. Reply with the summary only, in the same language as the text.", n);
    crate::functions::ai::helpers::ask(&key, &system, &t, &model, 600, 0.2)
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("aiSummarize", message),
    }
}
