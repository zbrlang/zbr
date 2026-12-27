use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let keys = keys_from(&args, 0);
    if keys.is_empty() {
        return FnOutput::error("jsonArrayMin", crate::error_messages::required(1, "key"));
    }
    with_array("jsonArrayMin", ctx, &keys, |arr| match all_numbers(arr) {
        Some(values) if !values.is_empty() => {
            FnOutput::Text(fmt_num(values.into_iter().reduce(f64::min).unwrap_or(0.0)))
        }
        _ => FnOutput::error(
            "jsonArrayMin",
            "the array is empty or holds something that is not a number",
        ),
    })
}
