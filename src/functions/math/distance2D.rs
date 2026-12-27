use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let (x1, y1, x2, y2) = (
        num(args, 0, "x1")?,
        num(args, 1, "y1")?,
        num(args, 2, "x2")?,
        num(args, 3, "y2")?,
    );
    Ok(fmt_num(((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt()))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("distance2D", message),
    }
}
