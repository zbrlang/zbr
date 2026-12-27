use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?;
    let n = t.chars().count();
    if n > 10000 {
        return Err(crate::error_messages::too_long(1, "text", 10000, n));
    }
    Ok(t.bytes()
        .map(|b| format!("{:08b}", b))
        .collect::<Vec<String>>()
        .join(" "))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("textToBinary", message),
    }
}
