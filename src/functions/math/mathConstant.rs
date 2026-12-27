use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let name = text(args, 0, "name")?.to_lowercase();
    let value = match name.as_str() {
        "pi" => std::f64::consts::PI,
        "e" => std::f64::consts::E,
        "tau" => std::f64::consts::TAU,
        "phi" => (1.0 + 5f64.sqrt()) / 2.0,
        "sqrt2" => std::f64::consts::SQRT_2,
        _ => {
            return Err(crate::error_messages::expected_choice(
                1,
                "name",
                "pi, e, tau, phi, sqrt2",
                &name,
            ))
        }
    };
    match args.get(1) {
        Some(s) if !s.trim().is_empty() => {
            let d = int(args, 1, "decimals", 0, 15)? as usize;
            Ok(format!("{:.*}", d, value))
        }
        _ => Ok(format!("{}", value)),
    }
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("mathConstant", message),
    }
}
