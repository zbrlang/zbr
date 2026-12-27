use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let first = maybe(args, 0);
    let second = maybe(args, 1);
    let separator = sep(args, 2, ",");
    let other = items(&second, &separator);
    let mut out: Vec<&str> = Vec::new();
    for item in items(&first, &separator) {
        if other.contains(&item) && !out.contains(&item) {
            out.push(item);
        }
    }
    Ok(out.join(&separator))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("listIntersection", message),
    }
}
