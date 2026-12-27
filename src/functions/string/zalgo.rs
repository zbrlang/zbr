use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    use rand::Rng;
    let t = text(args, 0, "text")?;
    let n = t.chars().count();
    if n > 1000 {
        return Err(crate::error_messages::too_long(1, "text", 1000, n));
    }
    let mut rng = rand::thread_rng();
    let mut out = String::new();
    for c in t.chars() {
        out.push(c);
        if !c.is_whitespace() {
            for _ in 0..rng.gen_range(1..=4) {
                out.push(char::from_u32(0x300 + rng.gen_range(0..0x70)).unwrap_or('\u{301}'));
            }
        }
    }
    Ok(out)
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("zalgo", message),
    }
}
