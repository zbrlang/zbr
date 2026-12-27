use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;
use serde_json::Value;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let size = crate::tryf!("jsonArrayChunk", int(&args, 0, "size", 1, 100000)) as usize;
    let keys = keys_from(&args, 1);
    if keys.is_empty() {
        return FnOutput::error("jsonArrayChunk", crate::error_messages::required(2, "key"));
    }
    with_array_mut("jsonArrayChunk", ctx, &keys, |arr| {
        let chunks: Vec<Value> = arr.chunks(size).map(|c| Value::Array(c.to_vec())).collect();
        *arr = chunks;
        FnOutput::Empty
    })
}
