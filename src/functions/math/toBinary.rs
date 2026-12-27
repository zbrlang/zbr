use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let v = int(args, 0, "number", i64::MIN + 1, i64::MAX)?;
    Ok(if v < 0 {
        format!("-{:b}", -v)
    } else {
        format!("{:b}", v)
    })
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("toBinary", message),
    }
}
