use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let v = num(args, 0, "number")?;
    if v <= 0.0 {
        return Err("the number must be greater than zero".to_string());
    }
    if args.get(1).map(|s| s.trim().is_empty()).unwrap_or(true) {
        return Ok(fmt_num(v.ln()));
    }
    let base = num(args, 1, "base")?;
    if base <= 0.0 || base == 1.0 {
        return Err("the base must be greater than zero and not 1".to_string());
    }
    Ok(fmt_num(v.ln() / base.ln()))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("logarithm", message),
    }
}
