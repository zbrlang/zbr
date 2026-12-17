use super::helpers::{component_arg, kind_name, output, BUTTON, SECTION, TEXT_DISPLAY, THUMBNAIL};
use crate::context::{DiscordContext, FnOutput};
use serde_json::{json, Value};

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    if args.len() < 2 || args.len() > 4 {
        return FnOutput::error(
            "section",
            "expected 1 to 3 ZtextDisplay components followed by one accessory",
        );
    }

    let last = args.len() - 1;
    let accessory = match component_arg("section", last + 1, &args[last]) {
        Ok(a) => a,
        Err(e) => return e,
    };
    let accessory_kind = accessory.get("type").and_then(Value::as_u64).unwrap_or(0);
    if accessory_kind != THUMBNAIL && accessory_kind != BUTTON {
        return FnOutput::error(
            "section",
            format!(
                "the last argument must be ZthumbnailV2 or ZbuttonV2, got {}",
                kind_name(accessory_kind)
            ),
        );
    }

    let mut texts: Vec<Value> = Vec::new();
    for (index, text) in args[..last].iter().enumerate() {
        let value = match component_arg("section", index + 1, text) {
            Ok(v) => v,
            Err(e) => return e,
        };
        let kind = value.get("type").and_then(Value::as_u64).unwrap_or(0);
        if kind != TEXT_DISPLAY {
            return FnOutput::error(
                "section",
                format!(
                    "argument {} must be ZtextDisplay, got {}",
                    index + 1,
                    kind_name(kind)
                ),
            );
        }
        texts.push(value);
    }

    output(json!({ "type": SECTION, "components": texts, "accessory": accessory }))
}
