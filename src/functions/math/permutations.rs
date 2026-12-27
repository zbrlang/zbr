use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let n = int(args, 0, "n", 0, 1000)? as u128;
    let r = int(args, 1, "r", 0, 1000)? as u128;
    if r > n {
        return Ok("0".to_string());
    }
    let mut result: u128 = 1;
    for i in 0..r {
        result = result
            .checked_mul(n - i)
            .ok_or_else(|| "the result is too large".to_string())?;
    }
    Ok(result.to_string())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("permutations", message),
    }
}
