use super::helpers::parse_f64;
use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let mut best = f64::NEG_INFINITY;
    for (i, arg) in args.iter().enumerate() {
        let n = match parse_f64(arg, "max", i + 1, "value") {
            Ok(v) => v,
            Err(e) => return e,
        };
        if n > best {
            best = n;
        }
    }
    let s = if best.fract() == 0.0 && best.abs() < 1e15 {
        format!("{}", best as i64)
    } else {
        format!("{}", best)
    };
    FnOutput::Text(s)
}
