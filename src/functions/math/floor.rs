use super::helpers::parse_f64;
use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let n = match parse_f64(&args[0], "floor", 1, "value") {
        Ok(v) => v,
        Err(e) => return e,
    };
    FnOutput::Text((n.floor() as i64).to_string())
}
