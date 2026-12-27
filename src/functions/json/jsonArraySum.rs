use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let keys = keys_from(&args, 0);
    if keys.is_empty() {
        return FnOutput::error("jsonArraySum", crate::error_messages::required(1, "key"));
    }
    with_array("jsonArraySum", ctx, &keys, |arr| match all_numbers(arr) {
        Some(values) => FnOutput::Text(fmt_num(values.iter().sum())),
        None => FnOutput::error(
            "jsonArraySum",
            "the array holds something that is not a number",
        ),
    })
}
