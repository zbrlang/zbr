use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::utility::colors;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let (r, g, b) = colors::parse(&text(args, 0, "hex")?)
        .ok_or_else(|| crate::error_messages::expected_hex_color(1, "hex", &args[0]))?;
    Ok((((r as u32) << 16) | ((g as u32) << 8) | b as u32).to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("hexToInt", message),
    }
}
