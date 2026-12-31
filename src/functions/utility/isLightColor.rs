use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::utility::colors;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let (r, g, b) = colors::parse(&text(args, 0, "color")?)
        .ok_or_else(|| crate::error_messages::expected_hex_color(1, "color", &args[0]))?;
    Ok(yes(
        0.299 * r as f64 + 0.587 * g as f64 + 0.114 * b as f64 >= 128.0
    ))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("isLightColor", message),
    }
}
