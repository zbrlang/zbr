use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;

#[allow(unused_variables)]
fn go(args: &[String]) -> Result<String, String> {
    let t = text(args, 0, "text")?;
    let re =
        regex::Regex::new(r"<(a?):([A-Za-z0-9_]{2,32}):(\d{17,20})>").map_err(|e| e.to_string())?;
    Ok(match re.captures(&t) {
        Some(c) => {
            serde_json::json!({"name": &c[2], "id": &c[3], "animated": &c[1] == "a"}).to_string()
        }
        None => String::new(),
    })
}

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    match go(&args) {
        Ok(value) => FnOutput::Text(value),
        Err(message) => FnOutput::error("parseEmoji", message),
    }
}
