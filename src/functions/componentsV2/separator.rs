use super::helpers::{output, SEPARATOR};
use crate::context::{DiscordContext, FnOutput};
use serde_json::json;

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let divider = match args.get(0).map(|s| s.as_str()) {
        None | Some("") | Some("true") => true,
        Some("false") => false,
        Some(other) => {
            return FnOutput::error(
                "separator",
                crate::error_messages::expected_boolean(1, "divider", other),
            )
        }
    };
    let spacing = match args.get(1).map(|s| s.to_lowercase()) {
        None => 1,
        Some(s) if s.is_empty() || s == "small" => 1,
        Some(s) if s == "large" => 2,
        Some(other) => {
            return FnOutput::error(
                "separator",
                crate::error_messages::expected_choice(2, "spacing", "small, large", &other),
            )
        }
    };

    output(json!({ "type": SEPARATOR, "divider": divider, "spacing": spacing }))
}
