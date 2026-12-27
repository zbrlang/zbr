use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let list = maybe(args, 0);
    let separator = sep(args, 3, ",");
    let parts = items(&list, &separator);
    let start = int(args, 1, "start", 1, 1_000_000)? as usize;
    let end = int_or(args, 2, "end", 1, 1_000_000, parts.len() as i64)? as usize;
    if start > parts.len() || end < start {
        return Ok(String::new());
    }
    Ok(parts[start - 1..end.min(parts.len())].join(&separator))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("listSlice", message),
    }
}
