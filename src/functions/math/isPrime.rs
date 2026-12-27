use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let n = int(args, 0, "number", 0, 1_000_000_000_000_000)? as u64;
    if n < 2 {
        return Ok(yes(false));
    }
    if n % 2 == 0 {
        return Ok(yes(n == 2));
    }
    let mut i = 3u64;
    while i * i <= n {
        if n % i == 0 {
            return Ok(yes(false));
        }
        i += 2;
    }
    Ok(yes(true))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("isPrime", message),
    }
}
