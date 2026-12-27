use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let ts = int(args, 0, "timestamp", -62_135_596_800, 253_402_300_799)?;
    let mut left = ts - chrono::Utc::now().timestamp();
    if left <= 0 {
        return Ok("0s".to_string());
    }
    let units = [("d", 86400), ("h", 3600), ("m", 60), ("s", 1)];
    let mut parts: Vec<String> = Vec::new();
    for (name, size) in units {
        let count = left / size;
        left %= size;
        if count > 0 && parts.len() < 2 {
            parts.push(format!("{}{}", count, name));
        }
    }
    Ok(parts.join(" "))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("countdownText", message),
    }
}
