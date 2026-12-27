use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;
use serde_json::Value;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let start = crate::tryf!("jsonArraySlice", int(&args, 0, "start", 0, 1_000_000)) as usize;
    let end_arg = maybe(&args, 1);
    let keys = keys_from(&args, 2);
    if keys.is_empty() {
        return FnOutput::error("jsonArraySlice", crate::error_messages::required(3, "key"));
    }
    with_array_mut("jsonArraySlice", ctx, &keys, |arr| {
        let end = if end_arg.trim().is_empty() {
            arr.len()
        } else {
            match end_arg.trim().parse::<usize>() {
                Ok(v) => v.min(arr.len()),
                Err(_) => {
                    return FnOutput::error(
                        "jsonArraySlice",
                        crate::error_messages::expected_integer(2, "end", &end_arg),
                    )
                }
            }
        };
        let kept: Vec<Value> = if start >= end {
            Vec::new()
        } else {
            arr[start..end].to_vec()
        };
        *arr = kept;
        FnOutput::Empty
    })
}
