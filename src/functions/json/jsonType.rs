use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;
use serde_json::Value;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let keys = keys_from(&args, 0);
    with_value("jsonType", ctx, &keys, |found| {
        FnOutput::Text(
            match found {
                Some(Value::Object(_)) => "object",
                Some(Value::Array(_)) => "array",
                Some(Value::String(_)) => "string",
                Some(Value::Number(_)) => "number",
                Some(Value::Bool(_)) => "boolean",
                Some(Value::Null) => "null",
                None => "none",
            }
            .to_string(),
        )
    })
}
