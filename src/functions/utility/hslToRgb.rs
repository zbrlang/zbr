use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::utility::colors;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let (h, s, l) = (num(args, 0, "h")?, num(args, 1, "s")?, num(args, 2, "l")?);
    let (r, g, b) = colors::from_hsl(h, s, l);
    Ok(format!("{}, {}, {}", r, g, b))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("hslToRgb", message),
    }
}
