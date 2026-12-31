use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::utility::colors;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let n = int(args, 0, "number", 0, 16_777_215)? as u32;
    Ok(colors::hex((
        ((n >> 16) & 255) as u8,
        ((n >> 8) & 255) as u8,
        (n & 255) as u8,
    )))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("intToHex", message),
    }
}
