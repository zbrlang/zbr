use crate::context::{DiscordContext, FnOutput};

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let value = args.get(0).map(|s| s.trim()).unwrap_or("");
    let kind = if value.is_empty() {
        "empty"
    } else if value.parse::<f64>().map_or(false, |n| n.is_finite()) {
        "number"
    } else if value == "true" || value == "false" {
        "boolean"
    } else if (value.starts_with('{') || value.starts_with('['))
        && serde_json::from_str::<serde_json::Value>(value).is_ok()
    {
        "json"
    } else {
        "string"
    };
    FnOutput::Text(kind.to_string())
}
