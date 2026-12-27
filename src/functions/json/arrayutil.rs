use super::helpers::{get_at_path, get_mut_at_path, with_json};
use crate::context::{DiscordContext, FnOutput};
use serde_json::Value;

pub fn with_array_mut<F>(name: &str, ctx: &DiscordContext, keys: &[String], f: F) -> FnOutput
where
    F: FnOnce(&mut Vec<Value>) -> FnOutput,
{
    with_json(ctx, |obj| match obj {
        None => FnOutput::error(
            name,
            crate::error_messages::requires_first("ZjsonParse or ZjsonArray"),
        ),
        Some(root) => match get_mut_at_path(root, keys) {
            Some(Value::Array(arr)) => f(arr),
            Some(_) => FnOutput::error(name, "target is not an array"),
            None => FnOutput::error(name, "key path not found"),
        },
    })
}

pub fn with_array<F>(name: &str, ctx: &DiscordContext, keys: &[String], f: F) -> FnOutput
where
    F: FnOnce(&Vec<Value>) -> FnOutput,
{
    with_json(ctx, |obj| match obj {
        None => FnOutput::error(
            name,
            crate::error_messages::requires_first("ZjsonParse or ZjsonArray"),
        ),
        Some(root) => match get_at_path(root, keys) {
            Some(Value::Array(arr)) => f(arr),
            Some(_) => FnOutput::error(name, "target is not an array"),
            None => FnOutput::error(name, "key path not found"),
        },
    })
}

pub fn with_value<F>(name: &str, ctx: &DiscordContext, keys: &[String], f: F) -> FnOutput
where
    F: FnOnce(Option<&Value>) -> FnOutput,
{
    with_json(ctx, |obj| match obj {
        None => FnOutput::error(
            name,
            crate::error_messages::requires_first("ZjsonParse or ZjsonArray"),
        ),
        Some(root) => f(get_at_path(root, keys)),
    })
}

pub fn same(item: &Value, field: &str, wanted: &str) -> bool {
    match item.get(field) {
        Some(Value::String(s)) => s == wanted,
        Some(Value::Null) | None => false,
        Some(other) => other.to_string() == wanted,
    }
}

pub fn all_numbers(arr: &[Value]) -> Option<Vec<f64>> {
    arr.iter().map(|v| v.as_f64()).collect()
}
