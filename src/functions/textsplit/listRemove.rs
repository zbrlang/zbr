use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let list = maybe(args, 0);
    let value = text(args, 1, "value")?;
    let separator = sep(args, 2, ",");
    let kept: Vec<&str> = items(&list, &separator)
        .into_iter()
        .filter(|s| *s != value)
        .collect();
    Ok(kept.join(&separator))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("listRemove", message),
    }
}
