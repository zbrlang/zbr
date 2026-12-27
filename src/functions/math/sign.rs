use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let v = num(args, 0, "number")?;
    Ok(if v > 0.0 {
        "1"
    } else if v < 0.0 {
        "-1"
    } else {
        "0"
    }
    .to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("sign", message),
    }
}
