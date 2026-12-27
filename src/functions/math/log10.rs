use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let v = num(args, 0, "number")?;
    if v <= 0.0 {
        return Err("the number must be greater than zero".to_string());
    }
    Ok(fmt_num(v.log10()))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("log10", message),
    }
}
