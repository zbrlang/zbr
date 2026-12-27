use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;
use serde_json::Value;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let keys = keys_from(&args, 0);
    with_value("jsonLength", ctx, &keys, |found| match found {
        Some(Value::Array(a)) => FnOutput::Text(a.len().to_string()),
        Some(Value::Object(m)) => FnOutput::Text(m.len().to_string()),
        Some(Value::String(s)) => FnOutput::Text(s.chars().count().to_string()),
        Some(_) => FnOutput::Text("0".to_string()),
        None => FnOutput::error("jsonLength", "key path not found"),
    })
}
