use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;
use serde_json::Value;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let keys = keys_from(&args, 0);
    with_value("jsonKeys", ctx, &keys, |found| match found {
        Some(Value::Object(map)) => FnOutput::Text(
            Value::Array(map.keys().map(|k| Value::String(k.clone())).collect()).to_string(),
        ),
        Some(_) => FnOutput::error("jsonKeys", "target is not an object"),
        None => FnOutput::error("jsonKeys", "key path not found"),
    })
}
