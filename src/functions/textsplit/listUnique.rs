use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let list = maybe(args, 0);
    let separator = sep(args, 1, ",");
    let mut seen: Vec<&str> = Vec::new();
    for item in items(&list, &separator) {
        if !seen.contains(&item) {
            seen.push(item);
        }
    }
    Ok(seen.join(&separator))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("listUnique", message),
    }
}
