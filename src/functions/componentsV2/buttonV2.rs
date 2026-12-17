use super::helpers::{output, BUTTON};
use crate::context::{DiscordContext, FnOutput};
use crate::functions::embeds::helpers::validate_url;
use serde_json::{json, Map, Value};

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let custom_id = match args.get(0) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => return FnOutput::error("buttonV2", crate::error_messages::required(1, "customID")),
    };
    let label = args.get(1).filter(|s| !s.is_empty()).cloned();
    let style = match args.get(2) {
        Some(s) if !s.is_empty() => s.to_lowercase(),
        _ => "secondary".to_string(),
    };
    let style_number = match style.as_str() {
        "primary" => 1,
        "secondary" => 2,
        "success" => 3,
        "danger" => 4,
        "link" => 5,
        _ => {
            return FnOutput::error(
                "buttonV2",
                crate::error_messages::expected_choice(
                    3,
                    "style",
                    "primary, secondary, success, danger, link",
                    &style,
                ),
            )
        }
    };
    let disabled = matches!(args.get(3).map(|s| s.as_str()), Some("true"));
    let emoji = args.get(4).filter(|s| !s.is_empty()).cloned();

    if label.is_none() && emoji.is_none() {
        return FnOutput::error("buttonV2", "a button needs a label or an emoji");
    }

    let mut button = Map::new();
    button.insert("type".to_string(), json!(BUTTON));
    button.insert("style".to_string(), json!(style_number));
    if style_number == 5 {
        if let Err(e) = validate_url(&custom_id, "buttonV2") {
            return e;
        }
        button.insert("url".to_string(), Value::String(custom_id));
    } else {
        if custom_id.chars().count() > 100 {
            return FnOutput::error(
                "buttonV2",
                crate::error_messages::too_long(1, "customID", 100, custom_id.chars().count()),
            );
        }
        button.insert("custom_id".to_string(), Value::String(custom_id));
    }
    if let Some(label) = label {
        if label.chars().count() > 80 {
            return FnOutput::error(
                "buttonV2",
                crate::error_messages::too_long(2, "label", 80, label.chars().count()),
            );
        }
        button.insert("label".to_string(), Value::String(label));
    }
    if let Some(emoji) = emoji {
        if let Some(value) = super::helpers::emoji_value(&emoji) {
            button.insert("emoji".to_string(), value);
        }
    }
    button.insert("disabled".to_string(), Value::Bool(disabled));
    output(Value::Object(button))
}
