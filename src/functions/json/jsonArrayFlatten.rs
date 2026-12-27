use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;
use serde_json::Value;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let keys = keys_from(&args, 0);
    if keys.is_empty() {
        return FnOutput::error(
            "jsonArrayFlatten",
            crate::error_messages::required(1, "key"),
        );
    }
    with_array_mut("jsonArrayFlatten", ctx, &keys, |arr| {
        let mut out: Vec<Value> = Vec::with_capacity(arr.len());
        for item in arr.drain(..) {
            match item {
                Value::Array(inner) => out.extend(inner),
                other => out.push(other),
            }
        }
        *arr = out;
        FnOutput::Empty
    })
}
