use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?;
    let width = int(args, 1, "width", 1, 2000)? as usize;
    let fill = maybe(args, 2).chars().next().unwrap_or(' ');
    let len = t.chars().count();
    if len >= width {
        return Ok(t);
    }
    let total = width - len;
    let left = total / 2;
    let right = total - left;
    Ok(format!(
        "{}{}{}",
        fill.to_string().repeat(left),
        t,
        fill.to_string().repeat(right)
    ))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("centerText", message),
    }
}
