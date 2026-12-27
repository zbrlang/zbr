use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let field = crate::tryf!("jsonArrayRemove", text(&args, 0, "field"));
    let wanted = maybe(&args, 1);
    let keys = keys_from(&args, 2);
    if keys.is_empty() {
        return FnOutput::error("jsonArrayRemove", crate::error_messages::required(3, "key"));
    }
    with_array_mut("jsonArrayRemove", ctx, &keys, |arr| {
        if let Some(i) = arr.iter().position(|item| same(item, &field, &wanted)) {
            arr.remove(i);
        }
        FnOutput::Empty
    })
}
