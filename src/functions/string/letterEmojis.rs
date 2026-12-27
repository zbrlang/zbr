use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?;
    let n = t.chars().count();
    if n > 5000 {
        return Err(crate::error_messages::too_long(1, "text", 5000, n));
    }
    let mut parts: Vec<String> = Vec::new();
    for c in t.chars() {
        if c.is_ascii_alphabetic() {
            let index = c.to_ascii_lowercase() as u32 - 'a' as u32;
            parts.push(char::from_u32(0x1F1E6 + index).unwrap_or(c).to_string());
        } else if c.is_ascii_digit() {
            parts.push(format!("{}\u{FE0F}\u{20E3}", c));
        } else if c.is_whitespace() {
            parts.push(String::new());
        } else {
            parts.push(c.to_string());
        }
    }
    Ok(parts.join(" "))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("letterEmojis", message),
    }
}
