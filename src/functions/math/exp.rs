use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let v = num(args, 0, "number")?.exp();
    if !v.is_finite() {
        return Err("the result is too large".to_string());
    }
    Ok(fmt_num(v))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("exp", message),
    }
}
