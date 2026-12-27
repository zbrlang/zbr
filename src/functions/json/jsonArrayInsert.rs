use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;
use crate::functions::json::helpers::infer_value;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let index = crate::tryf!("jsonArrayInsert", int(&args, 0, "index", 0, 1_000_000)) as usize;
    let value = infer_value(&maybe(&args, 1));
    let keys = keys_from(&args, 2);
    if keys.is_empty() {
        return FnOutput::error("jsonArrayInsert", crate::error_messages::required(3, "key"));
    }
    with_array_mut("jsonArrayInsert", ctx, &keys, |arr| {
        if index > arr.len() {
            return FnOutput::error(
                "jsonArrayInsert",
                crate::error_messages::out_of_range(1, "index", 0, arr.len() as i64, index as i64),
            );
        }
        arr.insert(index, value);
        FnOutput::Empty
    })
}
