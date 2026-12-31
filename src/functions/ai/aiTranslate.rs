use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let key = text(args, 0, "apiKey")?;
    let t = text(args, 1, "text")?;
    let language = text(args, 2, "language")?;
    if language.chars().count() > 40 {
        return Err(crate::error_messages::too_long(
            3,
            "language",
            40,
            language.chars().count(),
        ));
    }
    let model = maybe(args, 3);
    let system = format!(
        "Translate the text into {}. Reply with the translation only.",
        language
    );
    crate::functions::ai::helpers::ask(&key, &system, &t, &model, 1500, 0.1)
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("aiTranslate", message),
    }
}
