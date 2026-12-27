use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let list = maybe(args, 0);
    let value = text(args, 1, "value")?;
    let separator = sep(args, 2, ",");
    Ok(items(&list, &separator)
        .iter()
        .position(|s| *s == value)
        .map(|i| (i + 1) as i64)
        .unwrap_or(-1)
        .to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("listIndexOf", message),
    }
}
