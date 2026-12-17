use super::helpers::{output, select_base, STRING_SELECT};
use crate::context::{DiscordContext, FnOutput};
use serde_json::Value;

pub fn run(args: Vec<String>, _ctx: &DiscordContext) -> FnOutput {
    let mut select = match select_base("selectV2", STRING_SELECT, &args) {
        Ok(s) => s,
        Err(e) => return e,
    };

    let mut options: Vec<Value> = Vec::new();
    for (index, text) in args.iter().enumerate().skip(5) {
        match serde_json::from_str::<Value>(text) {
            Ok(option)
                if option.get("label").is_some()
                    && option.get("value").is_some()
                    && option.get("type").is_none() =>
            {
                options.push(option)
            }
            _ => {
                return FnOutput::error(
                    "selectV2",
                    format!(
                        "argument {} must be ZselectOptionV2{{...}}, got '{}'",
                        index + 1,
                        text
                    ),
                )
            }
        }
    }
    if options.is_empty() || options.len() > 25 {
        return FnOutput::error(
            "selectV2",
            "a select menu needs 1 to 25 ZselectOptionV2 options",
        );
    }
    let max = select
        .get("max_values")
        .and_then(Value::as_u64)
        .unwrap_or(1) as usize;
    if max > options.len() {
        select.insert("max_values".to_string(), serde_json::json!(options.len()));
    }
    select.insert("options".to_string(), Value::Array(options));
    output(Value::Object(select))
}
