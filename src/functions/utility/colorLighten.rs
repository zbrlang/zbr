use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::utility::colors;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let c = colors::parse(&text(args, 0, "color")?)
        .ok_or_else(|| crate::error_messages::expected_hex_color(1, "color", &args[0]))?;
    let p = num(args, 1, "percent")?.clamp(0.0, 100.0);
    let (h, s, l) = colors::to_hsl(c);
    Ok(colors::hex(colors::from_hsl(
        h,
        s,
        l + (100.0 - l) * p / 100.0,
    )))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("colorLighten", message),
    }
}
