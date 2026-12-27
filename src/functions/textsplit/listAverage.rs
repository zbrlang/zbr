use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let nums = numbers(args, "list")?;
    if nums.is_empty() {
        return Err("the list has no numbers".to_string());
    }
    Ok(fmt_num(nums.iter().sum::<f64>() / nums.len() as f64))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("listAverage", message),
    }
}
