use super::helpers::{output, MEDIA_GALLERY};
use crate::context::{DiscordContext, FnOutput};
use serde_json::{json, Value};

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    if args.len() > 10 {
        return FnOutput::error("mediaGallery", "a gallery can have at most 10 items");
    }

    let mut items: Vec<Value> = Vec::new();
    for (index, text) in args.iter().enumerate() {
        match serde_json::from_str::<Value>(text) {
            Ok(item) if item.get("media").is_some() && item.get("type").is_none() => {
                items.push(item)
            }
            _ => {
                return FnOutput::error(
                    "mediaGallery",
                    format!(
                        "argument {} must be ZmediaItem{{...}}, got '{}'",
                        index + 1,
                        text
                    ),
                )
            }
        }
    }
    if items.is_empty() {
        return FnOutput::error("mediaGallery", "at least one ZmediaItem is required");
    }

    output(json!({ "type": MEDIA_GALLERY, "items": items }))
}
