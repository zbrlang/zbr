use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?;
    let re = regex::Regex::new(r"-?\d+(?:\.\d+)?").map_err(|e| e.to_string())?;
    let found: Vec<&str> = re.find_iter(&t).map(|m| m.as_str()).collect();
    Ok(found.join(&sep(args, 1, ",")))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("findNumbers", message),
    }
}
