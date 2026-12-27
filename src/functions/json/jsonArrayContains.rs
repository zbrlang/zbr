use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let value = crate::tryf!("jsonArrayContains", text(&args, 0, "value"));
    let keys = keys_from(&args, 1);
    if keys.is_empty() {
        return FnOutput::error(
            "jsonArrayContains",
            crate::error_messages::required(2, "key"),
        );
    }
    with_array("jsonArrayContains", ctx, &keys, |arr| {
        FnOutput::Text(yes(arr.iter().any(|v| show(v) == value)))
    })
}
