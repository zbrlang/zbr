use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    use rand::Rng;
    let mean = num(args, 0, "mean")?;
    let deviation = num(args, 1, "deviation")?;
    if deviation < 0.0 {
        return Err("the deviation cannot be negative".to_string());
    }
    let mut rng = rand::thread_rng();
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    let z = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
    Ok(fmt_num(mean + deviation * z))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("randomNormal", message),
    }
}
