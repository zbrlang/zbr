use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "number")?;
    let v: f64 = t
        .trim()
        .parse()
        .map_err(|_| crate::error_messages::expected_number(1, "number", &t))?;
    if !v.is_finite() {
        return Err(crate::error_messages::expected_number(1, "number", &t));
    }
    match args.get(1) {
        Some(s) if !s.trim().is_empty() => {
            let d = int(args, 1, "digits", 0, 15)? as usize;
            let formatted = format!("{:.*e}", d, v);
            let (mantissa, exponent) = formatted.split_once('e').unwrap_or((&formatted, "0"));
            let e: i32 = exponent.parse().unwrap_or(0);
            Ok(format!(
                "{}e{}{:02}",
                mantissa,
                if e < 0 { "-" } else { "+" },
                e.abs()
            ))
        }
        _ => Ok(fmt_num(v)),
    }
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("formatExponential", message),
    }
}
