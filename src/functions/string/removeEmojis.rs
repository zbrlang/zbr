use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?;
    let custom = regex::Regex::new(r"<a?:\w+:\d+>").map_err(|e| e.to_string())?;
    let cleaned = custom.replace_all(&t, "");
    Ok(cleaned
        .chars()
        .filter(|c| {
            let n = *c as u32;
            !((0x1F300..=0x1FAFF).contains(&n)
                || (0x2600..=0x27BF).contains(&n)
                || (0x1F1E6..=0x1F1FF).contains(&n)
                || (0x2190..=0x21FF).contains(&n)
                || (0x2B00..=0x2BFF).contains(&n)
                || n == 0xFE0F
                || n == 0x200D
                || n == 0x20E3)
        })
        .collect())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("removeEmojis", message),
    }
}
