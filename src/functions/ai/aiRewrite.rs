use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let key = text(args, 0, "apiKey")?;
    let t = text(args, 1, "text")?;
    let style = text(args, 2, "style")?;
    if style.chars().count() > 80 {
        return Err(crate::error_messages::too_long(
            3,
            "style",
            80,
            style.chars().count(),
        ));
    }
    let model = maybe(args, 3);
    let system = format!(
        "Rewrite the text in this style: {}. Keep the meaning. Reply with the rewritten text only.",
        style
    );
    crate::functions::ai::helpers::ask(&key, &system, &t, &model, 1500, 0.7)
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("aiRewrite", message),
    }
}
