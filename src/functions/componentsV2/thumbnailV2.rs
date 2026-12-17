use super::helpers::{output, spoiler_arg, THUMBNAIL};
use crate::context::{DiscordContext, FnOutput};
use crate::functions::embeds::helpers::validate_url;
use serde_json::{json, Map, Value};

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let url = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => return FnOutput::error("thumbnailV2", crate::error_messages::required(1, "url")),
    };
    if let Err(e) = validate_url(&url, "thumbnailV2") {
        return e;
    }
    let description = args.get(1).filter(|s| !s.is_empty()).cloned();
    let spoiler = match spoiler_arg("thumbnailV2", 3, args.get(2)) {
        Ok(s) => s,
        Err(e) => return e,
    };

    let mut thumbnail = Map::new();
    thumbnail.insert("type".to_string(), json!(THUMBNAIL));
    thumbnail.insert("media".to_string(), json!({ "url": url }));
    if let Some(description) = description {
        thumbnail.insert("description".to_string(), Value::String(description));
    }
    thumbnail.insert("spoiler".to_string(), Value::Bool(spoiler));
    output(Value::Object(thumbnail))
}
