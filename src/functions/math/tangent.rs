use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let angle = num(args, 0, "angle")?;
    let unit = sep(args, 1, "radians").to_lowercase();
    let radians = match unit.as_str() {
        "radians" => angle,
        "degrees" => angle.to_radians(),
        _ => {
            return Err(crate::error_messages::expected_choice(
                2,
                "unit",
                "radians, degrees",
                &unit,
            ))
        }
    };
    Ok(fmt_num(radians.tan()))
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("tangent", message),
    }
}
