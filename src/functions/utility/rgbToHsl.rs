use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::utility::colors;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let (r, g, b) = (
        int(args, 0, "r", 0, 255)? as u8,
        int(args, 1, "g", 0, 255)? as u8,
        int(args, 2, "b", 0, 255)? as u8,
    );
    let (h, s, l) = colors::to_hsl((r, g, b));
    Ok(format!(
        "{}, {}, {}",
        h.round() as i64,
        s.round() as i64,
        l.round() as i64
    ))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("rgbToHsl", message),
    }
}
