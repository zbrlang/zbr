use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::utility::colors;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let a = colors::luminance(
        colors::parse(&text(args, 0, "first")?)
            .ok_or_else(|| crate::error_messages::expected_hex_color(1, "first", &args[0]))?,
    );
    let b = colors::luminance(
        colors::parse(&text(args, 1, "second")?)
            .ok_or_else(|| crate::error_messages::expected_hex_color(2, "second", &args[1]))?,
    );
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    Ok(fmt_num(
        (((hi + 0.05) / (lo + 0.05)) * 100.0).round() / 100.0,
    ))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("colorContrast", message),
    }
}
