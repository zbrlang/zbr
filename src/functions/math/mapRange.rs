use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let value = num(args, 0, "value")?;
    let in_min = num(args, 1, "inMin")?;
    let in_max = num(args, 2, "inMax")?;
    let out_min = num(args, 3, "outMin")?;
    let out_max = num(args, 4, "outMax")?;
    if in_min == in_max {
        return Err("inMin and inMax must be different".to_string());
    }
    Ok(fmt_num(
        out_min + (value - in_min) * (out_max - out_min) / (in_max - in_min),
    ))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("mapRange", message),
    }
}
