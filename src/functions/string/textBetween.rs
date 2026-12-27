use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?;
    let start = text(args, 1, "start")?;
    let end = text(args, 2, "end")?;
    Ok(match t.find(&start) {
        Some(i) => {
            let rest = &t[i + start.len()..];
            match rest.find(&end) {
                Some(j) => rest[..j].to_string(),
                None => String::new(),
            }
        }
        None => String::new(),
    })
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("textBetween", message),
    }
}
