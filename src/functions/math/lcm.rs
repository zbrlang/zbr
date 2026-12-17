use super::helpers::parse_i64;
use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let a = match parse_i64(&args[0], "lcm", 1, "a") {
        Ok(v) => v.unsigned_abs(),
        Err(e) => return e,
    };
    let b = match parse_i64(&args[1], "lcm", 2, "b") {
        Ok(v) => v.unsigned_abs(),
        Err(e) => return e,
    };

    if a == 0 || b == 0 {
        return FnOutput::Text("0".to_string());
    }

    let gcd = {
        let mut x = a;
        let mut y = b;
        while y != 0 {
            x %= y;
            std::mem::swap(&mut x, &mut y);
        }
        x
    };

    match (a / gcd).checked_mul(b) {
        Some(result) => FnOutput::Text(result.to_string()),
        None => FnOutput::error("lcm", "result is too large"),
    }
}
