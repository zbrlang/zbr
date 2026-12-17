use super::helpers::{output, TEXT_DISPLAY};
use crate::context::{DiscordContext, FnOutput};
use serde_json::json;

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let content = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => return FnOutput::error("textDisplay", crate::error_messages::required(1, "content")),
    };
    if content.chars().count() > 4000 {
        return FnOutput::error(
            "textDisplay",
            crate::error_messages::too_long(1, "content", 4000, content.chars().count()),
        );
    }

    output(json!({ "type": TEXT_DISPLAY, "content": content }))
}
