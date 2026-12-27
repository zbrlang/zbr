use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let list = maybe(args, 0);
    let size = int(args, 1, "size", 1, 100000)? as usize;
    let separator = sep(args, 2, ",");
    let parts = items(&list, &separator);
    let chunks: Vec<serde_json::Value> = parts
        .chunks(size)
        .map(|c| {
            serde_json::Value::Array(
                c.iter()
                    .map(|s| serde_json::Value::String(s.to_string()))
                    .collect(),
            )
        })
        .collect();
    Ok(serde_json::Value::Array(chunks).to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("listChunk", message),
    }
}
