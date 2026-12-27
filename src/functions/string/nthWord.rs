use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?;
    let n = int(args, 1, "n", -100000, 100000)?;
    if n == 0 {
        return Err(crate::error_messages::out_of_range(2, "n", 1, 100000, 0));
    }
    let words: Vec<&str> = t.split_whitespace().collect();
    let index = if n > 0 {
        (n - 1) as usize
    } else {
        words.len().wrapping_sub((-n) as usize)
    };
    Ok(words.get(index).map(|w| w.to_string()).unwrap_or_default())
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("nthWord", message),
    }
}
