use crate::context::{DiscordContext, FnOutput};
use crate::functions::argtools::*;
use crate::functions::json::arrayutil::*;

#[allow(unused_variables)]
pub fn run(args: Vec<String>, ctx: &DiscordContext) -> FnOutput {
    let field = crate::tryf!("jsonArrayFindIndex", text(&args, 0, "field"));
    let wanted = maybe(&args, 1);
    let keys = keys_from(&args, 2);
    if keys.is_empty() {
        return FnOutput::error(
            "jsonArrayFindIndex",
            crate::error_messages::required(3, "key"),
        );
    }
    with_array("jsonArrayFindIndex", ctx, &keys, |arr| {
        let index = arr.iter().position(|item| same(item, &field, &wanted));
        FnOutput::Text(index.map(|i| i as i64).unwrap_or(-1).to_string())
    })
}
