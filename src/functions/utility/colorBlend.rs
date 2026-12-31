use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::utility::colors;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let a = colors::parse(&text(args, 0, "first")?)
        .ok_or_else(|| crate::error_messages::expected_hex_color(1, "first", &args[0]))?;
    let b = colors::parse(&text(args, 1, "second")?)
        .ok_or_else(|| crate::error_messages::expected_hex_color(2, "second", &args[1]))?;
    let ratio = if args.get(2).map(|s| s.trim().is_empty()).unwrap_or(true) {
        0.5
    } else {
        num(args, 2, "ratio")?.clamp(0.0, 1.0)
    };
    let mix = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * ratio).round() as u8;
    Ok(colors::hex((mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2))))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("colorBlend", message),
    }
}
