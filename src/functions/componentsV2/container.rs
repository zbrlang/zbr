use super::helpers::{children, output, CONTAINER, CONTAINER_CHILDREN};
use crate::context::{DiscordContext, FnOutput};
use crate::functions::embeds::helpers::validate_color;
use serde_json::{json, Map, Value};

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let color = match args.get(0) {
        Some(s) if !s.is_empty() && s.to_lowercase() != "none" => {
            match validate_color(s, "container") {
                Ok(c) => Some(c),
                Err(e) => return e,
            }
        }
        _ => None,
    };
    let components = match children("container", &args, 1, CONTAINER_CHILDREN) {
        Ok(c) => c,
        Err(e) => return e,
    };

    let mut container = Map::new();
    container.insert("type".to_string(), json!(CONTAINER));
    container.insert("components".to_string(), Value::Array(components));
    if let Some(color) = color {
        container.insert("accent_color".to_string(), json!(color));
    }
    output(Value::Object(container))
}
