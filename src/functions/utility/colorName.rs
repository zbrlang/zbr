use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::utility::colors;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    const NAMES: [(&str, (i32, i32, i32)); 20] = [
        ("black", (0, 0, 0)),
        ("white", (255, 255, 255)),
        ("red", (255, 0, 0)),
        ("green", (0, 128, 0)),
        ("blue", (0, 0, 255)),
        ("yellow", (255, 255, 0)),
        ("cyan", (0, 255, 255)),
        ("magenta", (255, 0, 255)),
        ("orange", (255, 165, 0)),
        ("purple", (128, 0, 128)),
        ("pink", (255, 192, 203)),
        ("brown", (139, 69, 19)),
        ("gray", (128, 128, 128)),
        ("silver", (192, 192, 192)),
        ("gold", (255, 215, 0)),
        ("navy", (0, 0, 128)),
        ("teal", (0, 128, 128)),
        ("maroon", (128, 0, 0)),
        ("olive", (128, 128, 0)),
        ("lime", (0, 255, 0)),
    ];
    let (r, g, b) = colors::parse(&text(args, 0, "color")?)
        .ok_or_else(|| crate::error_messages::expected_hex_color(1, "color", &args[0]))?;
    let (r, g, b) = (r as i32, g as i32, b as i32);
    let best = NAMES
        .iter()
        .min_by_key(|(_, c)| (c.0 - r).pow(2) + (c.1 - g).pow(2) + (c.2 - b).pow(2))
        .map(|(n, _)| n.to_string())
        .unwrap_or_default();
    Ok(best)
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("colorName", message),
    }
}
