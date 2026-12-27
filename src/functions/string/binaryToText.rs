use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?;
    let bits: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    if bits.is_empty() || bits.len() % 8 != 0 || !bits.chars().all(|c| c == '0' || c == '1') {
        return Err(
            "expected binary text made of 0 and 1 in groups of 8 in argument 1 (text)".to_string(),
        );
    }
    let bytes: Vec<u8> = bits
        .as_bytes()
        .chunks(8)
        .map(|chunk| chunk.iter().fold(0u8, |acc, b| (acc << 1) | (b - b'0')))
        .collect();
    String::from_utf8(bytes).map_err(|_| "binary text is not valid UTF-8 text".to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("binaryToText", message),
    }
}
