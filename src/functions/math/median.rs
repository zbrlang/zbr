use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let mut n = nums_from(args, 0, "number")?;
    n.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mid = n.len() / 2;
    Ok(fmt_num(if n.len() % 2 == 1 {
        n[mid]
    } else {
        (n[mid - 1] + n[mid]) / 2.0
    }))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("median", message),
    }
}
