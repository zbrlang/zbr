use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let n = nums_from(args, 0, "number")?;
    let mean = n.iter().sum::<f64>() / n.len() as f64;
    Ok(fmt_num(
        (n.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n.len() as f64).sqrt(),
    ))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("stddev", message),
    }
}
