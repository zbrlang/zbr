use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    use sha2::{Digest, Sha512};
    let t = text(args, 0, "text")?;
    Ok(Sha512::digest(t.as_bytes())
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("sha512", message),
    }
}
