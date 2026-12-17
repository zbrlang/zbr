use super::helpers::{emoji_value, output};
use crate::context::{DiscordContext, FnOutput};
use serde_json::{json, Map, Value};

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let label = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            return FnOutput::error(
                "selectOptionV2",
                crate::error_messages::required(1, "label"),
            )
        }
    };
    let value = match args.get(1) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => {
            return FnOutput::error(
                "selectOptionV2",
                crate::error_messages::required(2, "value"),
            )
        }
    };
    let description = args.get(2).filter(|s| !s.is_empty()).cloned();
    let default = matches!(args.get(3).map(|s| s.as_str()), Some("true"));
    let emoji = args.get(4).filter(|s| !s.is_empty()).cloned();

    for (position, name, text) in [(1, "label", &label), (2, "value", &value)] {
        if text.chars().count() > 100 {
            return FnOutput::error(
                "selectOptionV2",
                crate::error_messages::too_long(position, name, 100, text.chars().count()),
            );
        }
    }
    if let Some(d) = &description {
        if d.chars().count() > 100 {
            return FnOutput::error(
                "selectOptionV2",
                crate::error_messages::too_long(3, "description", 100, d.chars().count()),
            );
        }
    }

    let mut option = Map::new();
    option.insert("label".to_string(), Value::String(label));
    option.insert("value".to_string(), Value::String(value));
    if let Some(d) = description {
        option.insert("description".to_string(), Value::String(d));
    }
    option.insert("default".to_string(), Value::Bool(default));
    if let Some(emoji) = emoji.and_then(|e| emoji_value(&e)) {
        option.insert("emoji".to_string(), emoji);
    }
    output(json!(option))
}
