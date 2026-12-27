use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let n = int(args, 0, "number", i64::MIN + 1, i64::MAX)?;
    let a = n.unsigned_abs();
    let suffix = if (11..=13).contains(&(a % 100)) {
        "th"
    } else {
        match a % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    };
    Ok(format!("{}{}", n, suffix))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("toOrdinal", message),
    }
}
