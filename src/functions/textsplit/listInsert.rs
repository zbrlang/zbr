use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let list = maybe(args, 0);
    let separator = sep(args, 3, ",");
    let mut parts: Vec<String> = items(&list, &separator)
        .iter()
        .map(|s| s.to_string())
        .collect();
    let index = int(args, 1, "index", 1, parts.len() as i64 + 1)? as usize;
    let value = text(args, 2, "value")?;
    parts.insert(index - 1, value);
    Ok(parts.join(&separator))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("listInsert", message),
    }
}
